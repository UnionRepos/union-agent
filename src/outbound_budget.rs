//! Outbound cost and scheduling limits that do not change the durable session.
//!
//! Large tool results outside the newest working set are replaced only on the
//! provider-visible copy. The session still has the full output, and the stub
//! keeps the tool name and path so the model can read it again. File writes
//! whose paths are lexically proven disjoint may share a parallel batch.
//! Unknown, overlapping, scheme, or non-file tools stay serial.

use crate::model::{ContentBlock, Message, TextContent, ToolCall, ToolResultMessage};
use crate::tools::ToolEffects;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Component, Path};

/// Older tool output kept verbatim, newest first, before the rest is stubbed.
/// The tool results after the latest assistant message are never counted here:
/// that batch is what the model is about to use.
const OLDER_TOOL_RESULT_BUDGET_CHARS: usize = 32_000;

/// Payloads under this stay verbatim. A stub would cost more than it saves.
const STUB_MIN_CHARS: usize = 2_000;

const STUB_ERROR_HEAD_CHARS: usize = 400;
const LOCATOR_MAX_CHARS: usize = 180;

const DISJOINT_WRITE_TOOLS: &[&str] = &["edit", "hashline_edit", "write"];

/// One lexically normalized path. `..`, globs, and schemes are never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SchedPath {
    absolute: bool,
    parts: Vec<String>,
}

/// Effects plus the paths a call is allowed to touch in parallel.
#[derive(Debug, Clone)]
pub(crate) struct ScheduledCall {
    pub effects: ToolEffects,
    pub paths: Option<Vec<SchedPath>>,
}

/// Whether a parallel batch may be admitted for these effects.
///
/// Exclusive file writes are admitted only when the planner grouped them.
/// A later check still rejects a tool that gains process, network, or append
/// effects before it runs.
#[must_use]
pub(crate) const fn parallel_slot_may_start(effects: ToolEffects) -> bool {
    effects.parallel_safe() || effects.is_exclusive_write()
}

/// Whether the tool about to run still matches the admitted parallel batch.
#[must_use]
pub(crate) const fn parallel_slot_still_admits(
    admitted: ToolEffects,
    current: ToolEffects,
) -> bool {
    if current.parallel_safe() {
        return true;
    }
    admitted.is_exclusive_write() && current.is_exclusive_write()
}

/// True when [`shrink_outbound_tool_results`] would replace any payload.
#[must_use]
pub(crate) fn outbound_tool_results_need_shrink(messages: &[Message]) -> bool {
    !stub_indexes(messages).is_empty()
}

/// Replace old large tool results in `messages` with short stubs.
///
/// Call this on an owned outbound copy. Messages still owned by the session
/// must not be passed here.
pub(crate) fn shrink_outbound_tool_results(messages: &mut [Message]) {
    let indexes = stub_indexes(messages);
    if indexes.is_empty() {
        return;
    }
    let locators = tool_locators(messages);
    for index in indexes {
        let Some(replacement) = stub_replacement(&messages[index], &locators) else {
            continue;
        };
        messages[index] = replacement;
    }
}

/// Contiguous batches. Reads and network calls share a batch as before.
/// Exclusive writes share a batch only when every path is known and disjoint
/// from the paths already in that batch.
#[must_use]
pub(crate) fn plan_scheduled_batches(calls: &[ScheduledCall]) -> Vec<(usize, usize)> {
    if calls.is_empty() {
        return Vec::new();
    }
    let mut batches = Vec::new();
    let mut start = 0;
    for index in 1..calls.len() {
        if !batch_can_grow(calls, start, index, &calls[index]) {
            batches.push((start, index));
            start = index;
        }
    }
    batches.push((start, calls.len()));
    batches
}

/// Path set for a file write the scheduler is allowed to overlap with peers.
/// Missing, relative-versus-absolute, scheme, and `..` paths return `None`,
/// which keeps the call in its own batch.
#[must_use]
pub(crate) fn paths_for_tool_call(call: &ToolCall, effects: ToolEffects) -> Option<Vec<SchedPath>> {
    if !effects.is_exclusive_write() {
        return None;
    }
    let (name, args) = tool_target(call);
    if !DISJOINT_WRITE_TOOLS.contains(&name) {
        return None;
    }
    Some(vec![parse_sched_path(args.get("path")?.as_str()?)?])
}

fn stub_indexes(messages: &[Message]) -> Vec<usize> {
    let floor = large_result_floor(messages);
    let mut ordinal = 0usize;
    let mut indexes = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        let Message::ToolResult(result) = message else {
            continue;
        };
        let current = ordinal;
        ordinal += 1;
        if current < floor && payload_chars(result) >= STUB_MIN_CHARS {
            indexes.push(index);
        }
    }
    indexes
}

/// Tool-result ordinals before the latest assistant message, newest last.
fn older_payloads(messages: &[Message]) -> Vec<(usize, usize)> {
    let last_assistant = messages
        .iter()
        .rposition(|message| matches!(message, Message::Assistant(_)));
    let mut ordinal = 0usize;
    let mut older = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        let Message::ToolResult(result) = message else {
            continue;
        };
        let current = ordinal;
        ordinal += 1;
        if last_assistant.is_some_and(|assistant| index > assistant) {
            continue;
        }
        older.push((current, payload_chars(result)));
    }
    older
}

/// First tool-result ordinal whose large payload must stay verbatim.
/// Ordinals below it are eligible for stubbing. Results after the latest
/// assistant message sit at or above this floor.
fn large_result_floor(messages: &[Message]) -> usize {
    let older = older_payloads(messages);
    let mut used = 0usize;
    let mut floor = older.len();
    for (ordinal, payload) in older.iter().rev() {
        let next = used.saturating_add(*payload);
        if next > OLDER_TOOL_RESULT_BUDGET_CHARS {
            break;
        }
        used = next;
        floor = *ordinal;
    }
    floor
}

fn payload_chars(result: &ToolResultMessage) -> usize {
    result.content.iter().fold(0usize, |total, block| {
        total.saturating_add(match block {
            ContentBlock::Text(text) => text.text.len(),
            ContentBlock::Image(image) => image.data.len(),
            ContentBlock::Media(media) => media.data.len(),
            _ => 0,
        })
    })
}

fn tool_locators(messages: &[Message]) -> HashMap<String, String> {
    let mut locators = HashMap::new();
    for message in messages {
        let Message::Assistant(assistant) = message else {
            continue;
        };
        for block in &assistant.content {
            let ContentBlock::ToolCall(call) = block else {
                continue;
            };
            if let Some(locator) = locator_for_call(call) {
                locators.insert(call.id.clone(), locator);
            }
        }
    }
    locators
}

fn locator_for_call(call: &ToolCall) -> Option<String> {
    let (_name, args) = tool_target(call);
    let mut parts = Vec::new();
    for key in ["path", "command", "pattern", "url", "query"] {
        let Some(value) = args.get(key).and_then(Value::as_str) else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        parts.push(format!("{key}={}", clip_chars(value, LOCATOR_MAX_CHARS)));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

fn tool_target<'a>(call: &'a ToolCall) -> (&'a str, &'a Value) {
    if call.name == "xdev"
        && let (Some(name), Some(args)) = (
            call.arguments.get("name").and_then(Value::as_str),
            call.arguments.get("args"),
        )
    {
        return (name, args);
    }
    (call.name.as_str(), &call.arguments)
}

fn stub_replacement(message: &Message, locators: &HashMap<String, String>) -> Option<Message> {
    let Message::ToolResult(result) = message else {
        return None;
    };
    let locator = locators
        .get(result.tool_call_id.as_str())
        .map(String::as_str);
    let stub = stub_text(result, payload_chars(result), locator);
    Some(Message::tool_result(ToolResultMessage {
        tool_call_id: result.tool_call_id.clone(),
        tool_name: result.tool_name.clone(),
        content: vec![ContentBlock::Text(TextContent::new(stub))],
        details: small_details(result.details.as_ref()),
        is_error: result.is_error,
        timestamp: result.timestamp,
    }))
}

fn stub_text(result: &ToolResultMessage, payload: usize, locator: Option<&str>) -> String {
    let locator = locator.unwrap_or("path unknown");
    if result.is_error {
        let head = error_head(result);
        format!(
            "[Earlier {name} error omitted from this request. {locator} output_chars={payload}. head: {head}. Full output remains in the session.]",
            name = result.tool_name,
        )
    } else {
        format!(
            "[Earlier {name} result omitted from this request. {locator} output_chars={payload}. Full output remains in the session. Read the path again if you still need it.]",
            name = result.tool_name,
        )
    }
}

fn error_head(result: &ToolResultMessage) -> String {
    let text = result
        .content
        .iter()
        .find_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .unwrap_or("");
    let mut head = String::new();
    for ch in text.chars().take(STUB_ERROR_HEAD_CHARS) {
        if ch == '\n' || ch == '\r' {
            if !head.ends_with(' ') {
                head.push(' ');
            }
        } else {
            head.push(ch);
        }
    }
    if head.is_empty() {
        "no text".to_string()
    } else {
        head
    }
}

fn clip_chars(text: &str, max: usize) -> String {
    let mut clipped: String = text.chars().take(max).collect();
    if text.chars().nth(max).is_some() {
        clipped.push_str("...");
    }
    clipped
}

fn small_details(details: Option<&Value>) -> Option<Value> {
    let details = details?;
    (json_chars(details) < STUB_MIN_CHARS).then(|| details.clone())
}

fn json_chars(value: &Value) -> usize {
    match value {
        Value::Null => 4,
        Value::Bool(_) => 5,
        Value::Number(number) => number.to_string().len(),
        Value::String(text) => text.len(),
        Value::Array(items) => items
            .iter()
            .fold(2, |total, item| total.saturating_add(json_chars(item))),
        Value::Object(map) => map.iter().fold(2, |total, (key, item)| {
            total
                .saturating_add(key.len())
                .saturating_add(json_chars(item))
        }),
    }
}

fn batch_can_grow(
    calls: &[ScheduledCall],
    start: usize,
    end: usize,
    candidate: &ScheduledCall,
) -> bool {
    let effects = combined_effects(calls, start, end);
    if effects.compatible_with(candidate.effects) {
        return true;
    }
    if !(effects.is_exclusive_write() && candidate.effects.is_exclusive_write()) {
        return false;
    }
    let (Some(existing), Some(incoming)) = (
        batch_write_paths(calls, start, end),
        candidate.paths.as_deref(),
    ) else {
        return false;
    };
    proven_disjoint(&existing, incoming)
}

fn combined_effects(calls: &[ScheduledCall], start: usize, end: usize) -> ToolEffects {
    let mut effects = calls[start].effects;
    for call in &calls[start + 1..end] {
        effects = effects.union(call.effects);
    }
    effects
}

fn batch_write_paths(calls: &[ScheduledCall], start: usize, end: usize) -> Option<Vec<&SchedPath>> {
    let mut paths = Vec::new();
    for call in &calls[start..end] {
        if !call.effects.is_exclusive_write() {
            continue;
        }
        let found = call.paths.as_deref()?;
        if found.is_empty() {
            return None;
        }
        paths.extend(found);
    }
    if paths.is_empty() { None } else { Some(paths) }
}

fn proven_disjoint(existing: &[&SchedPath], incoming: &[SchedPath]) -> bool {
    if existing.is_empty() || incoming.is_empty() {
        return false;
    }
    let absolute = existing[0].absolute;
    if existing.iter().any(|path| path.absolute != absolute)
        || incoming.iter().any(|path| path.absolute != absolute)
    {
        return false;
    }
    incoming
        .iter()
        .all(|path| existing.iter().all(|kept| !paths_overlap(kept, path)))
}

fn paths_overlap(left: &SchedPath, right: &SchedPath) -> bool {
    left.parts
        .iter()
        .zip(right.parts.iter())
        .all(|(left, right)| left == right)
}

fn parse_sched_path(raw: &str) -> Option<SchedPath> {
    let raw = raw.trim();
    if raw.is_empty()
        || raw.contains('\0')
        || raw.contains("://")
        || raw.contains(['*', '?', '[', ']'])
    {
        return None;
    }
    let mut absolute = false;
    let mut parts = Vec::new();
    for component in Path::new(raw).components() {
        match component {
            Component::Prefix(_) | Component::ParentDir => return None,
            Component::RootDir => {
                if !parts.is_empty() {
                    return None;
                }
                absolute = true;
            }
            Component::CurDir => {}
            Component::Normal(part) => {
                let part = part.to_str()?;
                if part.is_empty() || part == "." || part == ".." {
                    return None;
                }
                parts.push(part.to_string());
            }
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(SchedPath { absolute, parts })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AssistantMessage, ToolCall};

    fn call(id: &str, name: &str, args: Value) -> ToolCall {
        ToolCall {
            id: id.to_string(),
            name: name.to_string(),
            arguments: args,
            thought_signature: None,
        }
    }

    fn assistant_call(id: &str, name: &str, args: Value) -> Message {
        Message::assistant(AssistantMessage {
            content: vec![ContentBlock::ToolCall(call(id, name, args))],
            ..AssistantMessage::default()
        })
    }

    fn assistant_text() -> Message {
        Message::assistant(AssistantMessage {
            content: vec![ContentBlock::Text(TextContent::new("done"))],
            ..AssistantMessage::default()
        })
    }

    fn result(id: &str, name: &str, body: &str, is_error: bool) -> Message {
        Message::tool_result(ToolResultMessage {
            tool_call_id: id.to_string(),
            tool_name: name.to_string(),
            content: vec![ContentBlock::Text(TextContent::new(body))],
            details: None,
            is_error,
            timestamp: 1,
        })
    }

    fn text_of(message: &Message) -> String {
        let Message::ToolResult(result) = message else {
            return String::new();
        };
        result
            .content
            .iter()
            .filter_map(|block| match block {
                ContentBlock::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    fn scheduled(effects: ToolEffects, path: Option<&str>) -> ScheduledCall {
        ScheduledCall {
            effects,
            paths: path.map(|path| vec![parse_sched_path(path).expect("path")]),
        }
    }

    #[test]
    fn current_tool_batch_stays_verbatim() {
        let body = "x".repeat(10_000);
        let mut messages = vec![assistant_call(
            "c",
            "read",
            serde_json::json!({"path": "a.rs"}),
        )];
        for index in 0..3 {
            messages.push(result(&format!("r{index}"), "read", &body, false));
        }
        shrink_outbound_tool_results(&mut messages);
        for message in messages.iter().skip(1) {
            assert_eq!(text_of(message), body);
        }
    }

    #[test]
    fn older_large_result_stubs_with_path_and_keeps_a_later_small_one() {
        let large = "y".repeat(20_000);
        let mut messages = vec![
            assistant_call("old", "read", serde_json::json!({"path": "src/old.rs"})),
            result("old", "read", &large, false),
            assistant_call("new", "read", serde_json::json!({"path": "src/new.rs"})),
            result("new", "read", &large, false),
            result("small", "grep", "one match", false),
            assistant_text(),
        ];
        shrink_outbound_tool_results(&mut messages);
        let stub = text_of(&messages[1]);
        assert!(stub.contains("path=src/old.rs"), "{stub}");
        assert!(!stub.contains(&large));
        assert_eq!(text_of(&messages[3]), large);
        assert_eq!(text_of(&messages[4]), "one match");
        let again = messages.clone();
        shrink_outbound_tool_results(&mut messages);
        assert_eq!(text_of(&messages[1]), text_of(&again[1]));
    }

    #[test]
    fn older_error_keeps_a_short_head() {
        let mut body = "boom at the start\n".to_string();
        body.push_str(&"e".repeat(40_000));
        let mut messages = vec![
            assistant_call("e", "bash", serde_json::json!({"command": "cargo test"})),
            result("e", "bash", &body, true),
            assistant_text(),
        ];
        shrink_outbound_tool_results(&mut messages);
        let stub = text_of(&messages[1]);
        assert!(stub.contains("error omitted"));
        assert!(stub.contains("command=cargo test"));
        assert!(stub.contains("head: boom at the start"));
        assert!(!stub.contains(&"e".repeat(3_000)));
    }

    #[test]
    fn disjoint_file_writes_share_a_batch_and_conflicts_do_not() {
        let write = ToolEffects::write();
        let ranges = plan_scheduled_batches(&[
            scheduled(write, Some("src/a.rs")),
            scheduled(write, Some("./src/b.rs")),
        ]);
        assert_eq!(ranges, vec![(0, 2)]);

        let same = plan_scheduled_batches(&[
            scheduled(write, Some("src/a.rs")),
            scheduled(write, Some("src/./a.rs")),
        ]);
        assert_eq!(same, vec![(0, 1), (1, 2)]);

        let nested = plan_scheduled_batches(&[
            scheduled(write, Some("src")),
            scheduled(write, Some("src/a.rs")),
        ]);
        assert_eq!(nested, vec![(0, 1), (1, 2)]);

        let mixed = plan_scheduled_batches(&[
            scheduled(write, Some("/tmp/a.rs")),
            scheduled(write, Some("a.rs")),
        ]);
        assert_eq!(mixed, vec![(0, 1), (1, 2)]);

        let unknown = plan_scheduled_batches(&[
            ScheduledCall {
                effects: write,
                paths: None,
            },
            scheduled(write, Some("src/b.rs")),
        ]);
        assert_eq!(unknown, vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn reads_still_share_a_batch_and_process_writes_stay_serial() {
        let ranges = plan_scheduled_batches(&[
            ScheduledCall {
                effects: ToolEffects::read(),
                paths: None,
            },
            ScheduledCall {
                effects: ToolEffects::network(),
                paths: None,
            },
        ]);
        assert_eq!(ranges, vec![(0, 2)]);

        let process = plan_scheduled_batches(&[
            scheduled(ToolEffects::write(), Some("src/a.rs")),
            ScheduledCall {
                effects: ToolEffects::write().union(ToolEffects::process()),
                paths: Some(vec![parse_sched_path("src/b.rs").expect("path")]),
            },
        ]);
        assert_eq!(process, vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn paths_follow_xdev_targets_and_reject_schemes() {
        let edit = call(
            "x",
            "xdev",
            serde_json::json!({"action": "run", "name": "edit", "args": {"path": "src/a.rs"}}),
        );
        assert!(paths_for_tool_call(&edit, ToolEffects::write()).is_some());
        let remote = call("w", "write", serde_json::json!({"path": "ssh://host/a.rs"}));
        assert!(paths_for_tool_call(&remote, ToolEffects::write()).is_none());
        let bash = call("b", "bash", serde_json::json!({"command": "true"}));
        assert!(paths_for_tool_call(&bash, ToolEffects::write()).is_none());
    }

    #[test]
    fn parallel_admission_rejects_a_read_that_becomes_a_write() {
        assert!(parallel_slot_still_admits(
            ToolEffects::read(),
            ToolEffects::read()
        ));
        assert!(!parallel_slot_still_admits(
            ToolEffects::read(),
            ToolEffects::write()
        ));
        assert!(parallel_slot_still_admits(
            ToolEffects::write(),
            ToolEffects::write()
        ));
        assert!(!parallel_slot_still_admits(
            ToolEffects::write(),
            ToolEffects::write().union(ToolEffects::process())
        ));
        assert!(parallel_slot_may_start(ToolEffects::write()));
        assert!(!parallel_slot_may_start(ToolEffects::process()));
    }
}

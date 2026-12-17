# Troubleshooting

This page collects common failures and practical fixes. If a behavior is still
being implemented, the relevant bead ID is listed for tracking.

## API keys and auth

**Symptom:** `Missing API key` or provider auth errors.

**Fixes:**
- Use env vars: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GOOGLE_API_KEY`, etc.
- Or set `--api-key` per run.
- Or store credentials in `~/.union-agent/agent/auth.json` via `/login` (Anthropic OAuth).

**Config precedence (most → least):**
1. `--api-key`
2. Unexpired OAuth/bearer credential in `auth.json`
3. Provider-specific environment variables, in the order declared by provider metadata
4. Stored API key in `auth.json`
5. Supported external coding-CLI credential (global auth storage only)
6. Inline `models.json` provider `apiKey` fallback, when the selected model supplies one

Provider-managed credentials are exceptions to the generic API-key chain:
Bedrock resolves the AWS credential chain/SigV4 at request time, and SAP AI
Core exchanges its client credentials for a bearer token rather than sending a
client secret as an API token.

## Provider errors (401/429/5xx)

**401/403:** Key missing or invalid. Confirm correct provider and key.

**429:** Rate limit. UnionAgent will retry if `retry.enabled` is true in settings.

**5xx/network:** Temporary provider outage or flaky network. Retry or switch models.

**Retry config** lives in `~/.union-agent/agent/settings.json`:
```json
{
  "retry": {
    "enabled": true,
    "maxRetries": 3,
    "baseDelayMs": 1000,
    "maxDelayMs": 30000
  }
}
```

## VCR mode (tests)

Tests that exercise provider streaming use recorded cassettes for determinism.

Environment variables:
- `VCR_MODE=record|playback|auto`
- `VCR_CASSETTE_DIR=tests/fixtures/vcr` (default)

Common fixes:
- Missing cassette: run with `VCR_MODE=record` once, then commit the cassette.
- No network in CI: use `VCR_MODE=playback`.
- Invalid `VCR_MODE`: only `record`, `playback`, or `auto` are accepted.

## Packages and extensions

**Symptom:** extensions or skills not found.

**Fixes:**
- Check package sources via `ua list`.
- Confirm settings in `~/.union-agent/agent/settings.json` or `.union-agent/settings.json`.
- Re-run `ua update` after adding a source.

Extension discovery is tracked under **bd-1e0** (install + resolution). If an
extension fails to load, expect diagnostics to improve as that bead lands.

**Symptom:** project-local packages, extensions, MCP configuration, or agent
profiles are not loading, or a "Trust this workspace?" prompt appears.

Project-local configuration can execute code (npm/git package installs run
lifecycle scripts; project extensions run JavaScript at session startup;
agent profiles choose child tool permissions and instructions), so
UnionAgent gates it behind a workspace trust decision (GH #151):

- On the first interactive launch in a workspace that declares such
  configuration, UnionAgent lists what would execute and asks once. The answer is
  remembered in `~/.union-agent/agent/workspace-trust.json`, keyed to the workspace
  path **and** a content digest — editing `.union-agent/settings.json` or anything
  under `.union-agent/extensions/`, project MCP configuration, or the discovered
  `.union-agent/agents/*.md` profiles re-prompts. Agent discovery includes the nearest
  ancestor directory when the current workspace has no agent directory.
- Non-interactive launches (`--mode rpc`, `-p/--print`, piped stdin) fail
  closed: project-local configuration is skipped for that run with a warning,
  and nothing is persisted.
- Automation: pass `--trust` once (persists the decision for the current
  content), set `UA_WORKSPACE_TRUST=trusted`/`untrusted` for a one-shot
  override, or set `"trustAllWorkspaces": true` in the **global**
  `~/.union-agent/agent/settings.json`.
- Explicit CLI resource paths (`-e/--extension`, `--skill`, ...) are treated
  as user consent and are never gated.
- To revoke trust, edit or delete the workspace's entry in
  `~/.union-agent/agent/workspace-trust.json`.
- If a running session reports `UA_WORKSPACE_TRUST_RESTART_REQUIRED`, restart
  UnionAgent to review the changed content and resolve resources under the new grant.
  Both terminal UIs preserve existing resources when reload is refused.

## Sessions (persistence + recovery)

Sessions live under:
```
~/.union-agent/agent/sessions/
```

Overrides:
- `UA_CODING_AGENT_DIR` (global base)
- `UA_SESSIONS_DIR` (sessions root)

**Corruption recovery:**
- Run with `--no-session` to bypass persistence.
- Move the offending `.jsonl` file out of the sessions dir.

Interactive UX parity for `/resume`, `/tree`, `/fork` is tracked by **bd-14cc**.

## Keybindings & hotkeys

Keybindings are loaded from:
```
~/.union-agent/agent/keybindings.json
```

If shortcuts don’t work as expected:
- Delete/rename the file to fall back to defaults.
- Confirm your terminal isn’t intercepting the keys.

Full keybinding parity (including `/hotkeys`) is tracked by **bd-3ip**.

## Terminal quirks

Some terminals reserve key combos (especially on Windows):
- `Ctrl+Enter` / `Alt+Enter` may be intercepted.
- Paste events can differ between terminals.

If a shortcut doesn’t trigger, try a different terminal or remap the key.
Interactive editor parity (autocomplete/bang/paste) is tracked by **bd-1iwi**.

## Missing system dependencies

The `grep` and `find` tools search in-process by default and need no
external binaries. "fd/rg is not available" errors only appear with
`"search_backend": "external"` in settings.json; either remove that
setting or install the binaries:

```bash
# Ubuntu/Debian
apt install ripgrep fd-find

# macOS
brew install ripgrep fd

# The fd binary might be named fdfind
ln -s $(which fdfind) ~/.local/bin/fd
```

## Tool output truncated

Large tool outputs are truncated to protect the context window. Ask for
specific ranges (e.g., “Read lines 2000-4000 of that file”).

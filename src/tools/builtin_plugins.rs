//! Built-in tools mounted as plugins.
//!
//! [`ToolRegistry`](super::ToolRegistry) asks this module to mount a name.
//! Host-coupled names (`ask`, `todo`, `submit_plan`) and unknown names mount
//! nothing. Config-gated tools join from [`mount_automatic`].

use std::path::Path;
use std::sync::Arc;

use super::{
    BashTool, EditTool, FindTool, GrepTool, HashlineEditTool, HubTool, JobsTool, LearnTool, LsTool,
    ManageSkillTool, ReadTool, Tool, WriteTool, search_backend_from_config,
};
use crate::config::Config;
use crate::workspace::WorkspaceHandle;

pub(super) struct MountCtx<'a> {
    pub(super) cwd: &'a Path,
    pub(super) config: Option<&'a Config>,
    pub(super) mutation_recorder: &'a Option<Arc<crate::undo::FileMutationRecorder>>,
    pub(super) workspace: &'a WorkspaceHandle,
    pub(super) project_trusted: bool,
    pub(super) workspace_trust_guard: Option<&'a crate::workspace_trust::WorkspaceTrustGuard>,
    pub(super) host_ask: &'a crate::ask::AskTool,
    pub(super) image_auto_resize: bool,
    pub(super) block_images: bool,
    pub(super) shell_path: &'a Option<String>,
    pub(super) shell_command_prefix: &'a Option<String>,
}

pub(super) fn mount_named(name: &str, ctx: &MountCtx<'_>) -> Option<Box<dyn Tool>> {
    let cwd = ctx.cwd;
    let config = ctx.config;
    let image_auto_resize = ctx.image_auto_resize;
    let block_images = ctx.block_images;
    let workspace = ctx.workspace;
    let shell_path = ctx.shell_path;
    let shell_command_prefix = ctx.shell_command_prefix;
    let mutation_recorder = ctx.mutation_recorder;
    let project_trusted = ctx.project_trusted;
    let workspace_trust_guard = ctx.workspace_trust_guard;
    let host_ask = ctx.host_ask;
    let mut tools: Vec<Box<dyn Tool>> = Vec::new();
    match name {
        "read" => tools.push(Box::new(
            ReadTool::with_settings(cwd, image_auto_resize, block_images)
                .with_url_policy(
                    config
                        .and_then(|c| c.read.as_ref())
                        .and_then(|r| r.url_allow_private_targets)
                        .unwrap_or(false),
                )
                .with_workspace(workspace.clone()),
        )),
        "bash" => tools.push(Box::new(
            BashTool::with_shell(cwd, shell_path.clone(), shell_command_prefix.clone())
                .with_mediation(config.and_then(|c| c.bash.clone())),
        )),
        "edit" => tools.push(Box::new(
            EditTool::new(cwd)
                .with_mutation_recorder(mutation_recorder.clone())
                .with_workspace(workspace.clone()),
        )),
        "write" => tools.push(Box::new(
            WriteTool::new(cwd)
                .with_output_enabled(
                    config
                        .and_then(|config| config.out.as_ref())
                        .and_then(|settings| settings.enabled)
                        .unwrap_or(false),
                )
                .with_mutation_recorder(mutation_recorder.clone())
                .with_workspace(workspace.clone()),
        )),
        "grep" => tools.push(Box::new(
            GrepTool::with_backend(cwd, search_backend_from_config(config))
                .with_url_policy(
                    config
                        .and_then(|c| c.read.as_ref())
                        .and_then(|r| r.url_allow_private_targets)
                        .unwrap_or(false),
                )
                .with_workspace(workspace.clone()),
        )),
        "find" => tools.push(Box::new(
            FindTool::with_backend(cwd, search_backend_from_config(config))
                .with_workspace(workspace.clone()),
        )),
        "ls" => tools.push(Box::new(LsTool::new(cwd).with_workspace(workspace.clone()))),
        "hashline_edit" => tools.push(Box::new(
            HashlineEditTool::new(cwd)
                .with_mutation_recorder(mutation_recorder.clone())
                .with_workspace(workspace.clone()),
        )),
        "jobs" => tools.push(Box::new(JobsTool::new())),
        "hub" => tools.push(Box::new(HubTool::new(cwd))),
        // Wall-clock awareness (gh #207, #103): read effects only; the
        // implementation lives in `crate::current_time`.
        "current_time" => {
            tools.push(Box::new(crate::current_time::CurrentTimeTool::new()));
        }
        "security_scan" => {
            tools.push(Box::new(crate::security_scan::SecurityScanTool::new(cwd)));
        }
        "web_search" => tools.push(Box::new(crate::web_search::WebSearchTool::new())),
        "eval" => tools.push(Box::new(crate::eval::EvalTool::new(cwd))),
        "github" => tools.push(Box::new(crate::github::GithubTool::new(
            cwd,
            config.and_then(|c| c.gh_path.as_deref()),
        ))),
        // "ask" is session-host-coupled (its picker handler is
        // installed by the interactive host) and joins via
        // extend_tools in main.rs/sdk.rs, like "todo".
        "ast_grep" => tools.push(Box::new(crate::ast_tools::AstGrepTool::new(cwd))),
        "ast_edit" => tools.push(Box::new(
            crate::ast_tools::AstEditTool::new(cwd)
                .with_mutation_recorder(mutation_recorder.clone()),
        )),
        "lsp" => tools.push(Box::new(
            crate::lsp::LspTool::new(cwd, config).with_mutation_recorder(mutation_recorder.clone()),
        )),
        "debug" => tools.push(Box::new(crate::debug::DebugTool::new(cwd, config))),
        "inspect_image" => {
            let vision_model = config
                .and_then(|c| c.media.as_ref())
                .and_then(|m| m.vision_model.clone());
            let vision_provider = config
                .and_then(|c| c.media.as_ref())
                .and_then(|m| m.vision_provider.clone());
            tools.push(Box::new(
                crate::media_tools::InspectImageTool::with_defaults(
                    cwd,
                    vision_provider,
                    vision_model,
                )
                .with_workspace(workspace.clone()),
            ));
        }
        "read_media" => {
            let max_bytes = config
                .and_then(|c| c.media.as_ref())
                .and_then(|m| m.max_bytes);
            tools.push(Box::new(
                crate::media_tools::ReadMediaTool::new(cwd)
                    .with_max_bytes(max_bytes)
                    .with_workspace(workspace.clone()),
            ));
        }
        "generate_image" => {
            let media = config.and_then(|c| c.media.as_ref());
            let provider = media.and_then(|m| m.image_gen_provider.clone());
            let model = media.and_then(|m| m.image_gen_model.clone());
            tools.push(Box::new(
                crate::media_tools::GenerateImageTool::with_defaults(cwd, provider, model)
                    .with_workspace(workspace.clone()),
            ));
        }
        "tts" => {
            let media = config.and_then(|c| c.media.as_ref());
            let provider = media.and_then(|m| m.tts_provider.clone());
            let voice = media.and_then(|m| m.tts_voice.clone());
            tools.push(Box::new(crate::media_tools::TtsTool::with_defaults(
                cwd, provider, voice,
            )));
        }
        "computer" => {
            let require_approval = config
                .and_then(|c| c.computer.as_ref())
                .and_then(|comp| comp.require_approval)
                .unwrap_or(true);
            tools.push(Box::new(
                crate::computer::ComputerTool::new(cwd)
                    .with_require_approval(require_approval)
                    .with_approval_handler({
                        let ask = host_ask.clone();
                        std::sync::Arc::new(move |request| {
                            let ask = ask.clone();
                            Box::pin(async move { ask.prompt_installed(request).await })
                        })
                    }),
            ));
        }
        "browser" => {
            let browser_cfg = config.and_then(|c| c.browser.as_ref());
            tools.push(Box::new(
                crate::browser::BrowserTool::new(cwd)
                    .with_domain_allowlist(browser_cfg.and_then(|b| b.domain_allowlist.clone()))
                    .with_configured_headless(browser_cfg.and_then(|b| b.headless)),
            ));
        }
        "subagent" => {
            let structured_results = config
                .and_then(|c| c.subagent_structured_results)
                .unwrap_or(false);
            let role_model_selection = config.and_then(crate::app::subagent_role_selection);
            tools.push(Box::new(
                crate::subagents::SubagentTool::new(cwd)
                    .with_project_trust(project_trusted)
                    .with_workspace_trust_guard(workspace_trust_guard.cloned())
                    .with_structured_results(structured_results)
                    .with_workspace(workspace.clone())
                    .with_secrets_settings(config.and_then(|config| config.secrets.as_ref()))
                    .with_role_model_selection(role_model_selection)
                    .with_model_config(config.cloned()),
            ));
        }
        // Nothing to build: either a host-coupled tool the session host
        // joins after construction (`ask`, `todo`, `submit_plan` — see
        // main.rs and sdk.rs) or a name ua does not have. The two are
        // told apart by [`ToolRegistry::KNOWN_TOOL_NAMES`], which is
        // what warns about the second; they cannot be told apart here,
        // because both do nothing.
        _ => {}
    }
    let mounted = tools.pop();
    if let Some(tool) = &mounted {
        let manifest = crate::plugins::builtin_tool_manifest(name);
        debug_assert!(
            manifest.is_some_and(|manifest| {
                manifest.slot == crate::plugins::Slot::Tool
                    && manifest.origin == crate::plugins::Origin::Builtin
                    && manifest.id == tool.name()
            }),
            "mounted tool `{name}` is not a builtin plugin"
        );
        let _ = (manifest, tool.name());
    }
    mounted
}

pub(super) fn mount_automatic(
    tools: &mut Vec<Box<dyn Tool>>,
    ctx: &MountCtx<'_>,
    automatic_allowed: impl Fn(&str) -> bool,
) {
    let cwd = ctx.cwd;
    let config = ctx.config;
    let workspace = ctx.workspace;
    let host_ask = ctx.host_ask;
    // Memory bank (bd-cv653.4.1): backend configuration supplies the bank;
    // a child's declared tool set also limits individual memory tools.
    // Check that admission before opening a store, which creates its dir.
    if config.is_some_and(|cfg| matches!(cfg.memory_backend(), "local" | "cass"))
        && ["retain", "recall", "reflect", "memory_edit", "learn"]
            .iter()
            .any(|name| automatic_allowed(name))
        && let Ok(store) = crate::memory::MemoryStore::open(cwd)
    {
        let store = std::sync::Arc::new(
            store.with_secrets_settings(config.and_then(|cfg| cfg.secrets.as_ref())),
        );
        if automatic_allowed("retain") {
            tools.push(Box::new(crate::memory::RetainTool::new(
                std::sync::Arc::clone(&store),
            )));
        }
        if automatic_allowed("recall") {
            tools.push(Box::new(
                crate::memory::RecallTool::new(std::sync::Arc::clone(&store))
                    .with_cass_history(config.is_some_and(|cfg| cfg.memory_backend() == "cass")),
            ));
        }
        if automatic_allowed("reflect") {
            tools.push(Box::new(
                crate::memory::ReflectTool::new(std::sync::Arc::clone(&store))
                    .with_secrets_settings(config.and_then(|cfg| cfg.secrets.as_ref())),
            ));
        }
        if automatic_allowed("memory_edit") {
            tools.push(Box::new(crate::memory::MemoryEditTool::new(
                std::sync::Arc::clone(&store),
            )));
        }
        if automatic_allowed("learn") {
            tools.push(Box::new(LearnTool::new(store)));
        }
    }

    // Media tools (bd-cv653.2.7): opt-in via config.media
    // Preserve explicit per-tool choices, including false, before using
    // the aggregate default. read_media has a separate opt-in.
    if let Some(media_cfg) = config.and_then(|c| c.media.as_ref()) {
        if automatic_allowed("inspect_image")
            && media_cfg
                .enable_inspect_image
                .or(media_cfg.enable_media)
                .unwrap_or(false)
            && !tools.iter().any(|t| t.name() == "inspect_image")
        {
            tools.push(Box::new(
                crate::media_tools::InspectImageTool::with_defaults(
                    cwd,
                    media_cfg.vision_provider.clone(),
                    media_cfg.vision_model.clone(),
                )
                .with_workspace(workspace.clone()),
            ));
        }
        if automatic_allowed("read_media")
            && media_cfg.enable_read_media.unwrap_or(false)
            && !tools.iter().any(|t| t.name() == "read_media")
        {
            tools.push(Box::new(
                crate::media_tools::ReadMediaTool::new(cwd)
                    .with_max_bytes(media_cfg.max_bytes)
                    .with_workspace(workspace.clone()),
            ));
        }
        if automatic_allowed("generate_image")
            && media_cfg
                .enable_generate_image
                .or(media_cfg.enable_media)
                .unwrap_or(false)
            && !tools.iter().any(|t| t.name() == "generate_image")
        {
            tools.push(Box::new(
                crate::media_tools::GenerateImageTool::with_defaults(
                    cwd,
                    media_cfg.image_gen_provider.clone(),
                    media_cfg.image_gen_model.clone(),
                )
                .with_workspace(workspace.clone()),
            ));
        }
        if automatic_allowed("tts")
            && media_cfg
                .enable_tts
                .or(media_cfg.enable_media)
                .unwrap_or(false)
            && !tools.iter().any(|t| t.name() == "tts")
        {
            tools.push(Box::new(crate::media_tools::TtsTool::with_defaults(
                cwd,
                media_cfg.tts_provider.clone(),
                media_cfg.tts_voice.clone(),
            )));
        }
    }

    // Computer tool (bd-cv653.2.5): opt-in via config.computer
    if let Some(comp_cfg) = config.and_then(|c| c.computer.as_ref())
        && automatic_allowed("computer")
        && comp_cfg.enable_computer.unwrap_or(false)
        && !tools.iter().any(|t| t.name() == "computer")
    {
        let require_approval = comp_cfg.require_approval.unwrap_or(true);
        tools.push(Box::new(
            crate::computer::ComputerTool::new(cwd)
                .with_require_approval(require_approval)
                .with_approval_handler({
                    let ask = host_ask.clone();
                    std::sync::Arc::new(move |request| {
                        let ask = ask.clone();
                        Box::pin(async move { ask.prompt_installed(request).await })
                    })
                }),
        ));
    }

    // Browser tool (bd-cv653.2.4): opt-in via config.browser
    if let Some(browser_cfg) = config.and_then(|c| c.browser.as_ref())
        && automatic_allowed("browser")
        && browser_cfg.enable_browser.unwrap_or(false)
        && !tools.iter().any(|t| t.name() == "browser")
    {
        tools.push(Box::new(
            crate::browser::BrowserTool::new(cwd)
                .with_domain_allowlist(browser_cfg.domain_allowlist.clone())
                .with_configured_headless(browser_cfg.headless),
        ));
    }

    // manage_skill (bd-cv653.4.2): CRUD over the isolated managed-skills
    // dir; available by default, subject to the load-mode filter below.
    if automatic_allowed("manage_skill") {
        tools.push(Box::new(ManageSkillTool));
    }
}

//! Plugin host.
//!
//! Every capability the agent exposes occupies one [`Slot`]: a tool, a
//! provider, a command, or another extension registration. Built-ins,
//! extensions, and MCP servers are plugins with different [`Origin`]s. Their
//! implementations stay in the historical modules and mount through this
//! contract. A [`Catalog`] keeps the mounted set. Replacing one origin drops
//! the plugins that origin no longer supplies.
//!
//! [`BUILTIN_TOOL_NAMES`] is the `--tools` catalog. The registry mounts those
//! names from [`crate::tools`]'s builtin plugin table. Provider route ids live
//! in [`BUILTIN_PROVIDER_IDS`]. CLI subcommand names live in
//! [`BUILTIN_COMMAND_IDS`]; `cli` keeps that slice as its preprocess catalog.

/// What a plugin contributes to the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    /// A model-callable tool.
    Tool,
    /// A model transport.
    Provider,
    /// A host CLI subcommand or an extension slash command.
    Command,
    /// An extension keyboard shortcut.
    Shortcut,
    /// An extension event subscription.
    EventHook,
    /// An MCP server definition supplied by an extension.
    ///
    /// Tools that server later mounts use [`Origin::Mcp`] and [`Slot::Tool`].
    McpServer,
    /// An extension CLI flag.
    Flag,
    /// An extension message renderer.
    Renderer,
}

/// Who supplied the plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Shipped with the host.
    Builtin,
    /// Loaded from an extension (JS, native, or WASM).
    Extension,
    /// Mounted from an MCP server. Wrappers still answer
    /// [`crate::tools::ToolOrigin::BuiltIn`], so `setActiveTools` leaves them
    /// mounted, and report this origin from [`crate::tools::Tool::plugin`].
    Mcp,
}

/// A plugin whose id is a static catalog entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manifest {
    /// Slot this plugin fills.
    pub slot: Slot,
    /// Who supplied it.
    pub origin: Origin,
    /// Catalog id. Tool ids are `--tools` names. Provider ids are route ids.
    pub id: &'static str,
}

impl Manifest {
    #[must_use]
    pub const fn builtin(slot: Slot, id: &'static str) -> Self {
        Self {
            slot,
            origin: Origin::Builtin,
            id,
        }
    }
}

/// A plugin mounted at runtime, including extension ids that are not `'static`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedPlugin {
    /// Slot this plugin fills.
    pub slot: Slot,
    /// Who supplied it.
    pub origin: Origin,
    /// Runtime id.
    pub id: String,
}

impl MountedPlugin {
    #[must_use]
    pub fn extension(slot: Slot, id: impl Into<String>) -> Self {
        Self {
            slot,
            origin: Origin::Extension,
            id: id.into(),
        }
    }

    /// A tool or command supplied by an MCP server.
    ///
    /// The id is the mounted name (`mcp__...` or `mcp_context_...`), not the
    /// server's original tool name.
    #[must_use]
    pub fn mcp(slot: Slot, id: impl Into<String>) -> Self {
        Self {
            slot,
            origin: Origin::Mcp,
            id: id.into(),
        }
    }

    #[must_use]
    pub fn from_builtin(manifest: Manifest) -> Self {
        Self {
            slot: manifest.slot,
            origin: manifest.origin,
            id: manifest.id.to_string(),
        }
    }
}

/// Mounted plugins, keyed by slot and id.
///
/// Built-in ids live in the constants below. Extension loaders retain one
/// catalog and replace [`Origin::Extension`] when a runtime reindexes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    mounted: std::collections::BTreeMap<(Slot, String), Origin>,
}

impl Catalog {
    /// Record a plugin. The same slot and id keep the latest origin.
    pub fn mount(&mut self, plugin: MountedPlugin) {
        self.mounted.insert((plugin.slot, plugin.id), plugin.origin);
    }

    /// Origin currently mounted at this slot and id.
    #[must_use]
    pub fn origin(&self, slot: Slot, id: &str) -> Option<Origin> {
        self.mounted.get(&(slot, id.to_string())).copied()
    }

    /// How many plugins are mounted.
    #[must_use]
    pub fn len(&self) -> usize {
        self.mounted.len()
    }

    /// Whether nothing is mounted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mounted.is_empty()
    }

    /// Every mounted plugin, in slot then id order.
    pub fn iter(&self) -> impl Iterator<Item = MountedPlugin> + '_ {
        self.mounted
            .iter()
            .map(|((slot, id), origin)| MountedPlugin {
                slot: *slot,
                origin: *origin,
                id: id.clone(),
            })
    }

    /// Drop plugins of `origin` that `next` does not still supply.
    ///
    /// Plugins of other origins stay. Returns the plugins that were removed.
    pub fn replace_origin(
        &mut self,
        origin: Origin,
        next: impl IntoIterator<Item = MountedPlugin>,
    ) -> Vec<MountedPlugin> {
        let next: Vec<MountedPlugin> = next.into_iter().collect();
        let mut removed = Vec::new();
        self.mounted.retain(|(slot, id), kept| {
            if *kept != origin {
                return true;
            }
            let still_mounted = next
                .iter()
                .any(|plugin| plugin.slot == *slot && plugin.id == *id && plugin.origin == origin);
            if still_mounted {
                return true;
            }
            removed.push(MountedPlugin {
                slot: *slot,
                origin,
                id: id.clone(),
            });
            false
        });
        for plugin in next {
            self.mount(plugin);
        }
        removed
    }
}

/// Names `--tools` will honour.
///
/// Host-coupled names (`ask`, `todo`, `submit_plan`) are listed here and
/// joined by the session host after the registry is built. Keep this aligned
/// with the mount table: a name here that mounts nothing is a silent drop,
/// and `tool_registry_builds_every_listed_name` fails on it.
pub const BUILTIN_TOOL_NAMES: &[&str] = &[
    "ast_edit",
    "ast_grep",
    "bash",
    "browser",
    "computer",
    "current_time",
    "debug",
    "edit",
    "eval",
    "find",
    "generate_image",
    "github",
    "grep",
    "hashline_edit",
    "hub",
    "inspect_image",
    "jobs",
    "ls",
    "lsp",
    "read",
    "read_media",
    "security_scan",
    "subagent",
    "tts",
    "web_search",
    "write",
    "ask",
    "todo",
    "submit_plan",
];

/// `ProviderRouteKind::as_str` values. A new built-in route has to land here
/// or the factory's debug assertion fails when that route is selected.
pub const BUILTIN_PROVIDER_IDS: &[&str] = &[
    "native:anthropic",
    "native:openai-completions",
    "native:openai-responses",
    "native:openai-codex-responses",
    "native:cohere",
    "native:cursor",
    "native:google",
    "native:google-gemini-cli",
    "native:google-vertex",
    "native:amazon-bedrock",
    "native:azure-openai",
    "native:github-copilot",
    "native:gitlab",
    "api:anthropic-messages",
    "api:openai-completions",
    "api:openai-responses",
    "api:openai-codex-responses",
    "api:cohere-chat",
    "api:google-generative-ai",
    "api:google-gemini-cli",
];

/// Manifest for a `--tools` name, when the catalog lists it.
#[must_use]
pub fn builtin_tool_manifest(name: &str) -> Option<Manifest> {
    let id = BUILTIN_TOOL_NAMES.iter().copied().find(|id| *id == name)?;
    Some(Manifest::builtin(Slot::Tool, id))
}

/// Manifest for a built-in provider route id.
///
/// # Panics
///
/// Debug builds panic when `id` is not in [`BUILTIN_PROVIDER_IDS`].
#[must_use]
pub fn builtin_provider(id: &'static str) -> Manifest {
    debug_assert!(
        BUILTIN_PROVIDER_IDS.contains(&id),
        "provider plugin `{id}` is not in the builtin catalog"
    );
    Manifest::builtin(Slot::Provider, id)
}

/// Clap names of the root CLI subcommands.
///
/// `cli::ROOT_SUBCOMMANDS` is this slice. A new subcommand has to land here or
/// the preprocess catalog and `root_subcommands_constant_matches_clap_parser`
/// disagree.
pub const BUILTIN_COMMAND_IDS: &[&str] = &[
    "install",
    "remove",
    "update",
    "update-index",
    "context-preview",
    "swarm-progress",
    "swarm-replay-preview",
    "validation-broker",
    "search",
    "info",
    "list",
    "config",
    "doctor",
    "migrate",
    "usage",
    "gc",
    "review",
    "rules",
    "handoff",
    "commit",
    "worktree",
    "completions",
    "__complete",
    "token",
    "stats",
    "profile",
    "import",
    "recover",
    "grievances",
    "self-update",
    "web",
    "gallery",
];

/// Manifest for a built-in CLI subcommand name.
///
/// # Panics
///
/// Debug builds panic when `id` is not in [`BUILTIN_COMMAND_IDS`].
#[must_use]
pub fn builtin_command(id: &'static str) -> Manifest {
    debug_assert!(
        BUILTIN_COMMAND_IDS.contains(&id),
        "command plugin `{id}` is not in the builtin catalog"
    );
    Manifest::builtin(Slot::Command, id)
}

#[cfg(test)]
mod tests {
    use super::{Catalog, MountedPlugin, Origin, Slot, builtin_command};

    #[test]
    fn mcp_and_extension_mounts_keep_their_origin() {
        let mcp = MountedPlugin::mcp(Slot::Tool, "mcp__docs_search");
        assert_eq!(mcp.slot, Slot::Tool);
        assert_eq!(mcp.origin, Origin::Mcp);
        assert_eq!(mcp.id, "mcp__docs_search");

        let command = MountedPlugin::extension(Slot::Command, "plan");
        assert_eq!(command.slot, Slot::Command);
        assert_eq!(command.origin, Origin::Extension);
        assert_eq!(command.id, "plan");

        let server = MountedPlugin::extension(Slot::McpServer, "docs");
        assert_eq!(server.slot, Slot::McpServer);
        assert_eq!(server.origin, Origin::Extension);
    }

    #[test]
    fn replace_origin_drops_only_that_origin() {
        let mut catalog = Catalog::default();
        catalog.mount(MountedPlugin::from_builtin(builtin_command("list")));
        catalog.mount(MountedPlugin::extension(Slot::Command, "plan"));
        catalog.mount(MountedPlugin::extension(Slot::Shortcut, "ctrl+k"));

        let removed = catalog.replace_origin(
            Origin::Extension,
            [MountedPlugin::extension(Slot::Command, "plan")],
        );

        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].slot, Slot::Shortcut);
        assert_eq!(catalog.origin(Slot::Command, "list"), Some(Origin::Builtin));
        assert_eq!(
            catalog.origin(Slot::Command, "plan"),
            Some(Origin::Extension)
        );
        assert_eq!(catalog.origin(Slot::Shortcut, "ctrl+k"), None);
        assert_eq!(catalog.len(), 2);
    }
}

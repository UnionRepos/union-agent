# UnionAgent documentation

`ua` is the binary. The repository is [UnionRepos/union-agent](https://github.com/UnionRepos/union-agent). Start with a task below. Pages not linked here are reference or archive, not the manual.

## Using UnionAgent

| I want to… | Read |
| --- | --- |
| Install and run `ua` | [Install](install.md) |
| Choose a model provider | [Providers](providers.md), [auth troubleshooting](provider-auth-troubleshooting.md) |
| Change settings | [Settings](settings.md) |
| See commands and keys | [Terminal UI](tui.md), [keybindings](keybindings.md) |
| Resume a session | [Sessions](session.md) |
| Fix startup or the terminal | [Terminal setup](terminal-setup.md), [troubleshooting](troubleshooting.md) |
| Point the model at language servers | [LSP setup](lsp-configuration.md) |

Run `ua --version` and keep the commit hash when a command is missing. Docs on `main` match the source tree. A binary you built earlier can be behind that tree.

### Where do I type this?

| Kind | Example | Where |
| --- | --- | --- |
| Shell | `ua --version`, `ua --help` | Your terminal, before a session |
| Slash command | `/help`, `/model` | The session editor |
| Tool | `read`, `bash`, `web_search` | Called by the model |
| Setting | `default_provider` | JSON in [settings](settings.md) |

## Instructions for the agent working on your project

These files configure the agent inside a repository you are working on. They are not the manual for building UnionAgent.

| Task | Guide |
| --- | --- |
| Project instructions | `AGENTS.md` or `CLAUDE.md` in that project. UnionAgent loads them as context. This repo's own `AGENTS.md` is for people changing UnionAgent. |
| Reusable instructions | [Skills](skills.md) |
| Prompts you invoke | [Prompt templates](prompt-templates.md) |
| Delegated agents | [Subagent definitions](subagent-definitions.md) |

## Developing UnionAgent and integrating with it

| Audience | Read |
| --- | --- |
| Contributors | [CONTRIBUTING](../CONTRIBUTING.md), [development](development.md) |
| Embedders | [SDK](sdk.md), [RPC](rpc.md) |
| Extension authors | [Extension architecture](extension-architecture.md), [compatibility](ext-compat.md), [troubleshooting](extension-troubleshooting.md) |

## Archive

[planning](planning/), [contracts](contracts/), and [evidence](evidence/) keep old audits, parity ledgers, and closeout records. They do not describe what your binary does today. The checked inventory and the unmeasured performance ledger live at the bottom of the [README](../README.md#checked-reference).

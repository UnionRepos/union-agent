# union_agent

Native coding agent for the terminal. The binary is `ua`.

Repository: <https://github.com/UnionRepos/union-agent>

This is an independent project. The Git history starts at its own root commit.

## Install

Build from this repository. Steps, the nightly pin, and the first session are in [docs/install.md](docs/install.md).

```bash
git clone https://github.com/UnionRepos/union-agent.git
cd union-agent
cargo build --release --bin ua
./target/release/ua --version
```

## Use

```bash
export ANTHROPIC_API_KEY=...    # or another key from docs/providers.md
ua                              # interactive session
ua -p "Explain this repository" # one shot
ua --continue                   # latest session
ua config                       # settings paths
```

| File | Scope |
| --- | --- |
| `~/.union-agent/agent/settings.json` | All projects |
| `.union-agent/settings.json` | This project |

Guides: [documentation home](docs/README.md). Provider ids: [docs/providers.md](docs/providers.md). Settings fields: [docs/settings.md](docs/settings.md).

Interactive UI is FrankenTUI. `--classic` selects the older UI. `--mode json` and `--mode rpc` are for scripts. Sessions are JSONL. SQLite is included in the default build.

## Documentation

| Need | Page |
| --- | --- |
| Install and first run | [docs/install.md](docs/install.md) |
| Task index | [docs/README.md](docs/README.md) |
| Contributing and CI | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Embed or extend | [docs/sdk.md](docs/sdk.md), [docs/rpc.md](docs/rpc.md), [docs/extension-architecture.md](docs/extension-architecture.md) |

`docs/planning/`, `docs/contracts/`, and `docs/evidence/` are archives. They are not the manual.

## Limitations

**Search backend availability varies**. `web_search` uses the configured ranked providers. A URL-aware `read` is still available when search is not configured.

## License

MIT with an OpenAI/Anthropic rider. See [LICENSE](LICENSE).

## Contributing

Issues and pull requests: [CONTRIBUTING.md](CONTRIBUTING.md). Public CI is GitHub Actions on `main`.

## Checked reference

Tests and `scripts/check_readme_evidence_freshness.py` still bind this part of the file. The introduction above is the user document. Performance figures below are unmeasured.

### 36 Built-in Tools

Tools are tiered so the model's live schema stays small while everything
remains reachable. The tier table and default enabled list live in
`src/xdev.rs`; `src/cli.rs` resolves CLI selection and optional-tool settings:

- **Essential** (always in the provider schema): `read`, `write`, `edit`,
  `bash`, `grep`, `find`, `ls`, `hashline_edit`, `ask`, `todo`,
  `web_search`, `submit_plan`, `current_time`, `xdev`
- **Discoverable** (registered, hidden from the schema until promoted via
  `xdev list/describe/run/promote`): `ast_grep`, `ast_edit`, `lsp`,
  `debug`, `manage_skill` — plus the memory-bank tools (`retain`,
  `recall`, `reflect`, `memory_edit`, `learn`) when `memory.backend` is
  `local` or `cass` (local memory plus read-only project history)
- **Default-enabled**: `jobs` (background bash job control) and `hub` (PTY
  service supervision), alongside the essential tier. The default `--tools`
  list names 19 tools; the registry adds `manage_skill` by default and, when any
  discoverable tool is enabled, the `xdev` dispatcher
- **Settings or `--tools` opt-in extras**: `eval` (`tools.enableEval`),
  `github` (`tools.enableGithub`), `security_scan`
  (`tools.enableSecurityScan`)
- **Settings-gated extras** (off until enabled in `settings.json`):
  `browser` (`browser.enableBrowser`), `computer`
  (`computer.enableComputer`), the media trio `inspect_image`,
  `generate_image`, `tts` (`media.enableInspectImage` /
  `media.enableGenerateImage` / `media.enableTts`), and `read_media`
  (`media.enableReadMedia`; inline video/audio for Gemini-family models)
- **Opt-in only**: `subagent` (`tools.enableSubagent` or `--tools`; it can
  start additional coding-agent processes)

| Tool | Description |
|------|-------------|
| `read` | Read files (images and http(s)/`skill://`-style URLs supported) |
| `write` / `edit` / `hashline_edit` | Create, surgically replace, or hashline-anchored edit files |
| `bash` | Shell with timeout, command mediation, optional PTY, background jobs |
| `grep` / `find` / `ls` | In-process content search, file discovery, listing |
| `web_search` | Ranked multi-provider web search with circuit breaking |
| `ask` / `todo` | Structured mid-turn option cards; persistent session task list |
| `submit_plan` | Submit a completed plan for approval when plan mode is active |
| `current_time` | The host's wall-clock time: UTC and local ISO-8601 timestamps, the UTC offset, Unix epoch seconds, weekday, and ISO week (the local zone follows `TZ`); takes no arguments. The system prompt carries only the date so the cached prefix stays stable; this tool is the clock |
| `xdev` | Dispatcher exposing the discoverable tier (`list/describe/run/promote`) |
| `ast_grep` / `ast_edit` | Structural code search and rewrite |
| `lsp` / `debug` | Language-server (14 ops) and DAP debugging (29 ops) bridges |
| `eval` | Persistent Python and JS kernels with cell semantics |
| `jobs` / `hub` | Background bash job control; PTY service supervision |
| `github` | `gh`-backed PR/issue/run operations |
| `security_scan` | Rule-pack security scanning to SARIF (`plan`/`run`/`disposition`/`compare`) |
| `manage_skill` + memory tools | Managed skills CRUD; opt-in project memory bank |
| `browser` | Headless Chromium automation over CDP (navigate, snapshot, click, type, screenshot) with a domain allowlist; settings-gated |
| `computer` | Desktop automation (displays, windows, screenshots, mouse/keyboard, clipboard); mutating actions require approval; settings-gated |
| `inspect_image` / `generate_image` / `tts` | Vision analysis of local images, image generation/editing, and text-to-speech through provider adapters; settings-gated |
| `read_media` | Attaches a local video/audio file (mp4, webm, mov, mp3, wav, m4a, ogg, flac) as a native media block (stored in session blob sidecars and staged via the Gemini Files API when large). Gemini, Gemini CLI, and Vertex Gemini models receive it natively; OpenAI audio-capable Chat models consume WAV/MP3; every other provider sees `[media omitted: <name>, <mime>, <size>]`. Hard cap 64 MiB per file (`media.maxBytes`); settings-gated |
| `subagent` | Delegate isolated work to named child agents |

All tools include automatic truncation for large outputs (2000 lines /
1MB), detailed metadata in responses, and process-tree cleanup for bash.

## Comparison

| Feature | UnionAgent |
| --- | --- |
| **Tools** | 36 built-in (19 in the default `--tools` list) |

### Options

| Option | Description |
| --- | --- |
| `--model <MODEL>` | Model to use (auto-select fallback: `openai-codex/gpt-5.6-sol`, then `openai/gpt-5.6`, then `anthropic/claude-sonnet-4-6`) |

### Subcommands

- `ua install`
- `ua remove`
- `ua update`
- `ua update-index`
- `ua context-preview`
- `ua swarm-progress`
- `ua swarm-replay-preview`
- `ua validation-broker`
- `ua search`
- `ua info`
- `ua list`
- `ua config`
- `ua doctor`
- `ua migrate`
- `ua usage`
- `ua gc`
- `ua review`
- `ua rules`
- `ua handoff`
- `ua commit`
- `ua worktree`
- `ua completions`
- `ua token`
- `ua stats`
- `ua profile`
- `ua import`
- `ua recover`
- `ua grievances`
- `ua self-update`
- `ua web`
- `ua gallery`

### Feature defaults

Default builds (`Cargo.toml` `[features].default`) enable `sqlite-sessions`, `tui`, `bpe-tokens`, and `ftui`. JSONL remains the session store unless configuration selects SQLite. `image-resize`, `jemalloc`, `clipboard`, `wasm-host`, `url-pdf`, `profiler`, and `syntax-highlighting` are opt-in. jemalloc stays on the opt-in jemalloc benchmark variants.

`[profile.release]` is `opt-level = 3`, `lto = "thin"`, `codegen-units = 8`, `panic = "abort"`, `strip = true`. Shipping builds use `--profile dist`, which inherits that profile and keeps `opt-level = 3`.

## Checked snapshots

These lines restate checked-in artifacts. They are historical snapshots, not a promise about the binary you just built.

- Unified evidence bundle, as regenerated `2026-11-21`: `30` total sections, `18` present, `12` missing, `0` invalid (bundle verdict: `partial`) *(from tests/evidence_bundle/index.json; historical snapshot)*
- Extension must-pass gate, as regenerated `2026-11-25`: `208/208` must-pass extensions passed (`0` failures); informational stretch set `17/19` passed — the May 2026 `123/123` snapshot predates the expanded corpus *(from tests/ext_conformance/reports/gate/must_pass_gate_verdict.json; historical snapshot)*
- Full-suite gate at its latest regeneration (`2026-11-25`): `19/20` gates passed with `13/14` blocking gates (`ext_must_pass` now passes at `208/208`; the sole remaining blocking failure is `practical_finish_checkpoint`, waiting on 1 open technical PERF-3X issue `bd-3ar8v.2.8`) *(from tests/full_suite_gate/full_suite_verdict.json; historical snapshot)*

## Current Evidence State

> **STATUS: UNMEASURED.** `claim_readiness.status = "blocked"`,
> `performance_claims_authorized = false`. The checked-in budget summary was
> regenerated on 2026-11-21 with `source_commit` unbound (`null`) and contains
> no measurements whatsoever: of `19` declared budgets, `0` PASS, `0` FAIL and
> `19` NO_DATA.
> *(from tests/perf/reports/budget_summary.json; no performance claim)*

Earlier revisions of this section reported four passing budgets — binary size,
idle memory, complex extension cold-load, event dispatch — carried over from a
v0.3.0 run. Those figures are not in the artifact this section cites, so they
are not repeated here. Until a strict run lands, treat UnionAgent's performance as
unmeasured rather than as good or bad.

| Budget | Status | Why |
|---|---|---|
| `startup_version_p95` | NO_DATA | benchmark lineage incomplete |
| `startup_full_agent_p95` | NO_DATA | benchmark lineage incomplete |
| `ext_cold_load_simple_p95` | NO_DATA | also fails its data contract: no measurement control captured |
| `ext_cold_load_complex_p95` | NO_DATA | also fails its data contract: no measurement control captured |
| `ext_load_60_total` | NO_DATA | benchmark lineage incomplete |
| `tool_call_latency_mean` | NO_DATA | needs a `unionjs_workload` run; generator at `scripts/perf/run_unionjs_workload.py` |
| `tool_call_throughput_min` | NO_DATA | same as above |
| `event_dispatch_p99` | NO_DATA | benchmark lineage incomplete |
| `context_graph_build_cold_p95` | NO_DATA | benchmark lineage incomplete |
| `context_graph_build_warm_p95` | NO_DATA | benchmark lineage incomplete |
| `context_incremental_update_p95` | NO_DATA | benchmark lineage incomplete |
| `context_planning_p95` | NO_DATA | benchmark lineage incomplete |
| `context_bundle_serialization_p95` | NO_DATA | benchmark lineage incomplete |
| `context_bundle_estimated_bytes_max` | NO_DATA | benchmark lineage incomplete |
| `policy_eval_p99` | NO_DATA | benchmark lineage incomplete |
| `idle_memory_rss` | NO_DATA | also fails its data contract: no measurement control captured |
| `sustained_load_rss_growth` | NO_DATA | benchmark lineage incomplete |
| `binary_size_release` | NO_DATA | also fails its data contract: no measurement control captured |
| `protocol_parse_p99` | NO_DATA | benchmark lineage incomplete |

Of the 19, 14 are CI-enforced and none of those has data. Blocking reason
codes: `budget_data_missing`, `ci_budget_data_missing`,
`correlation_id_missing`, `data_contract_failure`, `run_id_missing`,
`source_commit_unbound`, `strict_mode_disabled`.

Two adjacent gates, bound to their own artifacts rather than to the budget
summary:

| Gate | Status | Notes |
|---|---|---|
| `ext_must_pass` | pass | 208/208 must-pass extensions pass (100.0%, 0 failures; both `marckrenn-pi-sub` entries and `community/nicobailon-subagents` pass) |
| `evidence_bundle` | partial | 0 invalid sections; 18 present, 12 missing (all optional) |

Thresholds, categories, methodology and failing data contracts for every
budget are in [`tests/perf/reports/PERF_BUDGETS.md`](tests/perf/reports/PERF_BUDGETS.md),
which *is* generated from the summary. The recipe and its hidden contracts are
in [`docs/perf-budgets-recipe.md`](docs/perf-budgets-recipe.md).

### Keeping this section honest

This table is written by hand. It previously carried an "(auto-generated)"
label with no generator behind it, which is how it spent a month advertising
four passing budgets that the artifact did not contain. The label is gone, and
`scripts/check_readme_evidence_freshness.py` now binds every row above to the
artifact's status for that budget and fails on any disagreement. Run it after
any refresh:

```bash
# 1. Verify the DSR perf recipe is ready, and see what inputs are missing
#    before spending a build on them
bash scripts/perf/preflight_dsr_recipe.sh
python3 scripts/perf/preflight_budget_inputs.py

# 2. Build the release binary via DSR (the only authorized build path)
dsr build union_agent

# 3. Generate the canonical measurement artifacts
python3 scripts/perf/measure_idle_memory.py
python3 scripts/perf/measure_binary_size.py --no-build
python3 scripts/perf/run_ext_cold_load_complex.py
python3 scripts/perf/run_event_dispatch_scenario.py

# 4. Regenerate budget_summary.json and PERF_BUDGETS.md. This is the
#    generator; scripts/perf/render_perf_budgets_md.py is a stale duplicate
#    that overwrites the same path with a different, lossier format --
#    do not run it (bd-o9qzt).
UA_GENERATE_PERF_BUDGET_REPORT=1 \
  dsr quality --tool union_agent   # or the perf-budgets test under RCH

# 5. Rebuild the evidence bundle, restate the table above, and verify
python3 scripts/perf/rebuild_evidence_bundle.py
python3 scripts/check_readme_evidence_freshness.py
```

When `claim_readiness.status` flips from `blocked` to `ready` (or
`ready_with_advisories`), restate the table above from the regenerated
artifact; only then may the `Why Pi?` table numbers be promoted to current.

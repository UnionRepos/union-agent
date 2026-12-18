# Contributing

Repository: <https://github.com/UnionRepos/union-agent>. Default branch: `main`.

## Build

Follow [docs/install.md](docs/install.md). Use the nightly pinned in `rust-toolchain.toml`.

```bash
cargo build --release --bin ua
cargo fmt --all -- --check
```

## CI

Pushes to `main` run GitHub Actions:

| Workflow | What it does |
| --- | --- |
| `.github/workflows/ci.yml` | `cargo fmt`, Clippy `-D warnings`, tests, on Linux, macOS, and Windows |
| `.github/workflows/semver.yml` | API surface check |
| `.github/workflows/bench.yml` | Benchmarks |
| `.github/workflows/fuzz.yml` | Fuzz targets |

CI is the compile that matters. Do not treat a partial local run as a green tree.

`.dsr/` and `docs/releasing.md` describe an older release toolchain. They are not how this repository builds or publishes.

## Changes

- Work on `main`.
- Stage only the files you changed. Other people edit this tree at the same time.
- Do not delete files unless the maintainer asked for that deletion.
- `#![forbid(unsafe_code)]` stays in force.
- User-facing behavior belongs in [README.md](README.md) or a page linked from [docs/README.md](docs/README.md). `docs/planning/`, `docs/contracts/`, and `docs/evidence/` are archives.

Issues and pull requests are welcome.

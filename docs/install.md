# Install

This repository is [UnionRepos/union-agent](https://github.com/UnionRepos/union-agent).
Build `ua` from source. The old upstream curl installer does not belong to this remote.

## Requirements

- `rustup`
- The nightly in `rust-toolchain.toml` (`nightly-2026-08-31`)

`Cargo.toml` records Rust 1.97 as a numeric lower bound. Default builds still need that nightly: the FrankenTUI runtime uses unstable Unix process APIs. A newer stable compiler does not satisfy the pin.

FreeBSD and NetBSD also need a C toolchain and Clang for `rquickjs` bindgen. If discovery fails, set `LIBCLANG_PATH` to the directory that contains libclang.

## Build

```bash
git clone https://github.com/UnionRepos/union-agent.git
cd union-agent
cargo build --release --bin ua
./target/release/ua --version
```

The binary is `target/release/ua`. `cargo install --path .` installs the same binary into Cargo's bin directory.

A full `cargo test --all-targets` is a large job. Public CI runs it on push to `main` (see [CONTRIBUTING.md](../CONTRIBUTING.md)).

## First run

```bash
export ANTHROPIC_API_KEY=sk-ant-...
# or OPENAI_API_KEY, or another key named in docs/providers.md
ua
```

Other entry points:

```bash
ua -p "Explain this repository"
ua --continue
ua --list-providers
ua config
```

Settings are JSON:

| File | Scope |
| --- | --- |
| `~/.union-agent/agent/settings.json` | All projects |
| `.union-agent/settings.json` | This project |

Precedence and fields: [settings](settings.md). Provider ids and env vars: [providers](providers.md).

# AGENTS.md — LinFS (plugin)

This tree is a **portable plugin** of the rust-folder environment (`S:/rust`).
**Global rules first:** `S:/rust/GSV/AGENTS.md` · `S:/rust/GSV/docs/gsv/GSV_AGI_PATH.md`.
Open `S:/rust/GSV/gsv.code-workspace` (GSV first) so hub MCP, tickets, bands, and sprints stay wired. Do **not** copy the VDT kit here. Do **not** install User-scope Cursor MCP.

When a multi-agent workflow pattern is more relevant in PoolAI than here, copy the **idea** from `S:/rust/poolAI` — not PoolAI product files.

Local canon: [`docs/HANDOFF_NEW_SESSION.md`](docs/HANDOFF_NEW_SESSION.md) · [`docs/LINFS_SPEC.md`](docs/LINFS_SPEC.md). Cursor rules (LinFS-only, minimal): [`.cursor/rules/`](.cursor/rules/) — session/MSYS2 + git-band/gate always, Rust-first and Win32 I/O by globs. Gate: `cargo xtask gate` (fmt → clippy → test → deny per-graph → loc-audit `--stretch-96`). Let `rust-toolchain.toml` win (`unset RUSTUP_TOOLCHAIN`).

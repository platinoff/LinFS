# LinFS — FUNCTION_MANAGEMENT (симбіоз)

**Companion:** `S:/rust/GSV/docs/gsv/GSV_FUNCTION_MANAGEMENT.md` · [`GSV_ECOSYSTEM_SYMBIOSIS.md`](../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md) · [`GSV_AGI_PATH.md`](../../GSV/docs/gsv/GSV_AGI_PATH.md)  
**Шар:** plugin (FS) · **Repo:** `https://github.com/platinoff/LinFS` · **Branch:** `main`

## 1. Оголошені функції

| Функція | Модулі/шляхи | Статус | Примітка |
|---------|--------------|--------|----------|
| ext4/xfs/btrfs/f2fs mount on Windows | core crates/src | active | Product-specific FS behavior; see LinFS docs |
| chroot / Linux terminal integration | runtime/tooling modules | active | Environment-dependent; follow product gates |
| linfs-gui | GUI crate/module | active/dev | Keep product boundaries local |
| Loc/ratio/hygiene tooling | xtask/scripts as present | active | Rust-first |

## 2. Звірка / gates

- Rust gates: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` (as applicable), `cargo test`/product gates.
- Platform-dependent behavior (mount/chroot) requires target environment validation.

## 3. Дублі / межі (посилання на master §3)

- **D6** Loc-audit/ratio: intentional per-repo gate.
- **D7** Rolling logging: intentional per-repo if present.
- GSV is hub/orchestrator; LinFS owns FS product runtime only.

## 4. Owner-рішення / наступні кроки

- Keep Windows/Linux behavior claims tied to tested environments.
- Update skeleton on major FS/support matrix changes.

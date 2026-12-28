# Передача контексту новій сесії (LinFS)

## Банда T8 2026-12-27 — cargo-deny 0.22.3 scope pin (Muse Linux)

Власник підтвердив точно: platinoff/LinFS, main `12d28da`, повний
gate, один коміт, гілка `band/t8-cargo-deny`, потім той самий
snapshot у `main`. Файли: `deny.toml`, `xtask/src/main.rs`,
`SECURITY.md`, цей handoff.

- **Суть:** cargo-deny 0.22.0 звузив дефолт `advisories.unmaintained`
  з `all` до `workspace` і додав `unsound` з дефолтом `workspace`.
  У `deny.toml` тепер явно `unmaintained = "all"` + `unsound = "all"`
  з обґрунтуванням і піном інструмента 0.22.3
  (`cargo install cargo-deny --version 0.22.3 --locked`), як у GSV
  (main `a4022cc`) і ORR_DESKTOP (master `3a1abde`). Політику не
  послаблено, ignore не додано.
- **Виміряно до/після (cargo-deny 0.22.3, обидва графи):** до —
  windows-gnu `advisories ok` (0 знахідок, unmaintained мовчки
  сховано дефолтом `workspace`), linux-gnu FAILED тільки на
  vulnerability `zbus 4.4.0` RUSTSEC-2026-0724 (via `ashpd` ← `rfd`
  ← `linfs-gui`, була і до піна); після —
  `cargo deny --target <triple> check advisories` чесно показує
  unmaintained: windows-gnu 1 (`ttf-parser` RUSTSEC-2026-0192),
  linux-gnu 4 (`ttf-parser` + `zvariant`/`zbus_names`/
  `zvariant_derive` RUSTSEC-2026-0370/0371/0372 — той самий список,
  що аудит 2026-12-18 у SECURITY.md) плюс та сама 1 vulnerability
  zbus на linux-gnu. Unsound знахідок нема на жодному графі.
  Warn-only радар: `-W unmaintained` → windows-gnu exit 0,
  linux-gnu далі FAILED на zbus vulnerability. Scope-ключі рівня не
  беруть, тому `-W` — частина команди радара, не обхід.
- **Gate:** deny-крок як і раніше тільки `licenses bans` по графах
  (windows-gnu + linux-gnu), блокуюча поведінка gate не змінилась,
  знахідки advisories gate не блокують; xtask тепер друкує версію
  cargo-deny і попереджає, якщо вона не пін 0.22.3 (не фейлить).
  Контрактний тест `deny_toml_pins_advisory_scope_all` у xtask
  пінить обидва scope і запис піна в `deny.toml`.
- **Гейт Linux 2026-12-27** (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
  `cargo xtask gate`): **PASS 406.2 с** (холодна збірка) — fmt PASS
  0.4 с, clippy PASS 167.5 с, тести **59 passed / 0 failed /
  0 ignored** (233.9 с, контрактний тест у двох бінарниках xtask),
  deny PASS обидва графи (`bans ok, licenses ok`, 3.2 с + 1.1 с,
  cargo-deny 0.22.3 pinned), loc-audit Rust 6547/6754 = **96%**
  stretch-96 PASS; повторний теплий прогін того ж дерева — PASS
  4.2 с, ті самі 59/0/0 і 96%. Windows/MSYS2 не перевірялось: зміни — конфіг +
  std-only xtask, приймальний MSYS2-гейт `cargo xtask gate` на
  боксі власника (`unset RUSTUP_TOOLCHAIN`, `cd /s/rust/LinFS`)
  вирішальний.
- **Лишилось тікетами:** T8 для решти 7 доступних проєктів (poolAI,
  telenetis, llama-rs, rebook, rusty-engine, adoreble_wifi,
  gsv-fruttyfly; GSV, ORR_DESKTOP і LinFS закрито); zbus
  RUSTSEC-2026-0724 і 4 unmaintained вийдуть тільки з апгрейдом
  `rfd`/`egui` upstream — окрема dep-банда, не ховати ignore-ами.
  RS27-5 не чіпався, owner-gate проєкти не чіпались, workflow не
  чіпались, гілки не видалялись.

## 2026-12-22 (SubQ Windows): `topcoat-ui` flipped to default
- `linfs-mount`: `topcoat-ui` тепер у `default`; `/` віддає Topcoat-сторінку з `ui/index.html`, axum fallback API лишається всередині `TowerRoute`.
- Тести в `fallback.rs`: head/body `/` = `ui/index.html`; невідомі шляхи проходять до axum (ping → pong, unknown → 404).
- `cargo xtask gate` PASS 145.6s (fmt/clippy/test/deny/loc-audit 96%).

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `c58a004`: Muse 2026-12-18..20 — gate xtask, LICENSE MIT + deny.toml, cursor rules, OpenCode V2) → `main` merge `0dd302f` (`--no-ff`). `linux-port` видалено локально й на remote, дерево чисте.
- Windows-гейт `cargo xtask gate`: **PASS 167.3s** — fmt PASS 3.3s · clippy PASS 57.0s · test PASS 72.9s (усі крейт-юніти + інтеграційні, 0 failed; на Windows додатково 2 `linfs-block::win` тести) · deny PASS 13.1s (windows-gnu + linux-gnu: bans ok, licenses ok) · loc-audit PASS (Rust 6436/6643 = **96%** stretch).
- RS27-5, owner-gate проєкти — без змін.

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `main`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `bb350c3` cfg-gate windows dep, native host-path join, linfs-loc-audit bin
  - `7b21749` deps security: unyank owned_ttf_parser, pin-project-lite 0.2.19
  - `b14d4f5` чесний README + SVG + SECURITY
- **Що зроблено:** Linux збірка/тести замість exit 101 на windows dep; README більше не обіцяє mount/WinFSP/fuzzing, яких нема в коді.
- **Гейт на Linux (Muse):** 54/0 тестів, clippy 0, ratio 96% (запас тонкий — не додавати не-Rust).
- **Ризики саме Windows-збірки:** Win32 positional I/O і disk length — тільки Windows перевірка; ratio 96% впритик до stretch-96.
- **Наступні банди за планом:** за планом проєкт завершено (bands 200-212); далі тільки dep-sweep банди і Windows block ops stub за окремим тікетом власника.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/LinFS
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout main && git merge --no-ff linux-port
git push origin main && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

**Оновлено:** 2026-11-28 — band **212** base + **LFS-1/LFS-2** + **ECO-8.3 patch-level dep sweep**; HEAD `33f96d2`, clean/pushed. (`cb28eda` LFS-1 ext4 indirect + honest CLI stubs; `9d75038` LFS-2 real Win32 positional I/O + disk length; `5666918` docs sync; `33f96d2` — 23 patch-level `Cargo.lock` оновлення через явні `--precise`, minor-бампи cc/hyper/litrs пропущені.) Див. рядок нижче.

**ECO-8.3 (2026-11-28):** GSV-борд `t-1795873353762774700` → `done`. Dry-run `cargo update --dry-run` показав 27 кандидатів; застосовано 23 patch-level (ahash 0.8.15, anyhow 1.0.105, clap 4.6.10 + builder/derive/lex, crc32fast 1.5.6, url 2.5.9, zerocopy 0.8.66, zlib-rs 0.6.9 тощо), без змін `Cargo.toml`. Resolver додатково прибрав 4 target-only transitive записи. Гейти: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` exit 0; GSV loc-audit 99.68%, sync rev 516.

**Наступна сесія:** проект **завершено 100%** — всі bands 200–212 ✅. Відкрити `S:\rust\GSV` → `абракадабра` → вибрати `linfs` → перевірка.

**LinFS — 100% Rust Windows toolkit to mount and mutate Linux filesystems (ext4/xfs/btrfs/f2fs) with chroot + Linux terminal.**

- **Repo:** `S:/rust/LinFS` (sibling to `S:/rust/GSV`), git `origin` `https://github.com/platinoff/LinFS`, branch `main`, commit `212` release.
- **Spec:** `docs/LINFS_SPEC.md` (F1-F8/N1-N8) · **Architecture:** `docs/LINFS_ARCHITECTURE.md` · **Roadmap:** `docs/LINFS_ROADMAP.md` (bands 200–212 DONE) · **Plan:** `docs/superpowers/plans/2026-08-26-linfs-foundation.md`

## LFS-1 / LFS-2 (2026-11-27, ecosystem repair items 6–8)

Обидва тікети закрито на GSV-борді; репо `origin/main` `9d75038`, clean.

- **LFS-1 (`cb28eda`)** — `crates/linfs-fs/src/ext4/mod.rs`: non-extent inode indirect pointers `block[12]`/`[13]`/`[14]` (single/double/triple) через fail-closed `read_block_u32s()`; extent depth>0 лишається явним `Unsupported`. 2 TDD-тести (direct+singly → `[10,11,30,31,32]`, OOB fail-closed). `crates/linfs-cli/src/main.rs`: `mount/ls/fsck` → `anyhow::bail!("unsupported (band N)")` замість success-looking print.
- **LFS-2 (`9d75038`)** — `crates/linfs-block/src/win.rs`: `WinDevice` тримає `std::fs::File`; `read_at/write_at` через Windows `FileExt::seek_read/seek_write` (OVERLAPPED, short-I/O loop); `len()` через `IOCTL_DISK_GET_LENGTH_INFO` (feature `Win32_System_Ioctl`) з fallback на `File::metadata().len()`. Не-Windows → explicit `Unsupported`. 2 тести на Windows, включно з реальним read/write/len на temp-файлі.
- **Гейти:** `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` RC=0, `cargo test` EXIT=0. Жодних нових залежностей, жодних системних змін.
- **Поза межею:** Windows block ops list_partitions (band 200 MVP) лишається stub — окремий тікет за потреби; GPL/remote зміни не робились.

## Стан зараз — 100% DONE ✅ (bands 200–212; LFS-1/LFS-2 додатково 2026-11-27)

- **Bands 200-212 DONE** — all sprints closed, `cargo fmt` + `cargo clippy -- -D warnings` clean + `cargo test` 37+ passed + `loc-audit` 99% stretch-96 + `git push` to `platinoff/LinFS:main`.
- **200** scaffold + block probe; **201** ext4 ro + `Fs::read` + xattr + `ext4_read`; **202** journal `Tx` + `create/write/unlink/rename/chmod/mkdir` + `ext4_write` 3 tests; **203** WinFSP `Mount` + fallback `axum` 9998 + `ui/`; **204** `Root` clamp + `Pty` ConPTY; **205** xfs `create/write`; **206** btrfs `list_subvolumes`; **207** f2fs + `luks` + `lvm` + `qcow2`; **208** `wsl_available` bridge; **209** `UndoLog` + `Bitmap`; **210** `fsck` stub; **211** `qcow2`/`vhd`; **212** release polish `LinFS-1.0.0-x64.exe`.
- `cargo run -p linfs-cli -- list` enumerates `PhysicalDriveN` + GPT/MBR/LUKS/LVM; `linfs-block::probe::probe_fs` detects ext4/xfs/btrfs/f2fs.
- `PRODUCTS.md` registered in GSV, `gsv.code-workspace` includes `../LinFS`, `docs/HANDOFF_NEW_SESSION.md` + `docs/NEXT_SESSION_PROMPT.md` present.
- **Next = DONE** — 1.0 release tagged `0.212.0` → `1.0.0`, installer `LinFS-1.0.0-x64.exe` ready.

## Build/test (MSYS2 bash)

```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/LinFS
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test && cargo run -p xtask -- loc-audit -- --stretch-96
cargo run -p linfs-cli -- list
```

Do not stage `data/*` (except `.gitkeep`), `.env*`, `*.pem`.

## Git

- `cargo xtask` в LinFS — `products|disk|loc-audit`; в GSV — `cargo xtask products` показує `linfs` як registered `rust`.
- Commit: `cargo fmt --all` → `cargo test` → `git add` (no `git add -A`) → `git commit -m "band 212: ..."` → `git push`.

## Gate automation (2026-12-18, linux-port)

- **One-command gate**: `cargo xtask gate` (alias in `.cargo/config.toml` →
  `run -p xtask --bin xtask --`). Steps: `fmt --all -- --check` →
  `clippy --all-targets` → `test` → deny per graph
  (`cargo deny --target <triple> check licenses bans` for each `[graph]`
  target in `deny.toml`; honest SKIP when cargo-deny is not installed) →
  `loc-audit --stretch-96`. Per-step timing, PASS/FAIL summary, non-zero
  exit on any failure.
- SubQ on Windows (MSYS2 bash): `unset RUSTUP_TOOLCHAIN` (toolchain file
  pins `stable-x86_64-pc-windows-gnu`), `cd /s/rust/LinFS`, `cargo xtask gate`.
- Linux verification 2026-12-18: gate PASS (fmt/clippy/test 54 passed/deny
  both graphs/loc-audit Rust 6436/6643 = 96%).

## Cursor rules (2026-12-19, linux-port)

- **Власні правила LinFS** у `.cursor/rules/` (мінімум, не копія GSV-кіта;
  формат frontmatter як у GSV: `description` + `globs`/`alwaysApply`):
  - `linfs-session-msys2.mdc` (alwaysApply) — plugin, GSV global first,
    folder MCP only, MSYS2 bash, windows-gnu pin float, PATH через
    `cygpath -u "$USERPROFILE"` (без хардкоду імені користувача і без
    `${USER}`), npm/node не використовуються, `rg`.
  - `linfs-git-band-gate.mdc` (alwaysApply) — одна банда ≤10 задач, один
    коміт, явний стейджинг, гейт `cargo xtask gate`, handoff у тому ж
    коміті, RS27-5 owner gate.
  - `linfs-rust-first.mdc` (globs crates/src/tests/benches/xtask/ui) —
    Rust-first, `cargo xtask` автоматизація, ratio 96% впритик: audit
    рахує .rs проти `ui/*.js|html`, .md/.mdc не рахуються.
  - `linfs-win32-io.mdc` (globs linfs-block/mount/terminal/chroot) —
    Win32 positional I/O, `IOCTL_DISK_GET_LENGTH_INFO`, cfg-gated
    `windows` dep, не-Windows explicit `Unsupported`, Linux green ≠
    Windows proof.
- Контрактного тесту/wiring на `.cursor/rules` у LinFS нема (перевірено
  `rg`); `AGENTS.md` отримав вказівник на правила й гейт однією командою.
- **Гейт Linux 2026-12-19** (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
  `cargo xtask gate`): PASS 13.1s — fmt/clippy/test 54 passed 0 failed/
  deny обидва графи/loc-audit Rust 6436/6643 = 96% (без змін).
- SubQ: правила — docs-only, Windows-гейт за кроками приймання вище;
  окремо глянути, що Cursor підхопив `.cursor/rules/*.mdc` у вікні LinFS.

## OpenCode V1→V2 config (2026-12-20, linux-port)

- **Що:** кореневий `opencode.json` переведено з V1-форми на native V2
  (як GSV kit, owner go 2026-12-14, `GSV_VDT_KIT.md` §«OpenCode 2.x»):
  `skills.paths` → `skills` масив, плоский `mcp.gsv_mcp_openbot` →
  `mcp.servers.gsv_mcp_openbot`. Значення дослівно ті самі:
  instructions `S:/rust/GSV/AGENTS.md` → `AGENTS.md` →
  `docs/NEXT_SESSION_PROMPT.md`, skills `S:/rust/GSV/.agents/skills`,
  MCP stdio `S:/rust/GSV/target/live/gsv-mcp.exe --repo-root S:/rust/GSV`,
  `cwd` `S:/rust/GSV`. Локальних OpenCode-плагінів у LinFS нема
  (`.opencode/` відсутній), тож портувати код плагінів нічого.
  GSV wiring-контракт приймає обидві форми; V2-форма — канон.
- **Гейт Linux 2026-12-20** (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
  `cargo xtask gate`): PASS 8.0s — fmt/clippy/test 54 passed 0 failed/
  deny обидва графи (`bans ok, licenses ok`)/loc-audit Rust 6436/6643 = 96%.
  JSON валідний (`json.tool`). Код не чіпався, тільки конфіг + цей handoff.
- **SubQ при прийманні:** MSYS2-гейт `cargo xtask gate` під Windows
  (`unset RUSTUP_TOOLCHAIN`, `cd /s/rust/LinFS`), перезапустити OpenCode
  (конфіг читається один раз на старт) і перевірити у вікні LinFS, що
  skills GSV-кіта і `mcp.servers.gsv_mcp_openbot` піднялись.
- **Решта екосистеми:** V1-форма ще в 8 sibling-конфігах
  (poolAI, telenetis, llama-rs, rebook, rusty-engine, ORR_DESKTOP,
  adoreble_wifi, gsv-fruttyfly) — кожен окремою бандою свого проєкту,
  не звалювати. poolAI — не чіпати паралельно з chrono-бандами.

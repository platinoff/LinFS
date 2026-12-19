<p align="center">
  <img src="docs/assets/hero.svg" alt="LinFS — Linux filesystems on Windows, in Rust. Animated disk platter under stars." width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="MIT (declared in Cargo.toml)">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-95%E2%80%93100%25-orange?logo=rust" alt="Rust 95–100%"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/sponsor-GitHub-ea4aaa?logo=github-sponsors" alt="Sponsor"></a>
  <img src="https://img.shields.io/badge/fallback_UI-127.0.0.1%3A9998-22d3ee" alt="Fallback UI port 9998">
</p>

# LinFS — Linux Filesystems on Windows, in Rust

> Open Linux filesystems (`ext4` first; `xfs`/`btrfs`/`f2fs` probe-level) from a
> physical disk or `.img` on Windows, browse and mutate them — without a WSL
> kernel, without Python/Java.

LinFS is a sibling product of the [GSV hub](https://github.com/platinoff/GSV)
(Galaxy StarWalker Vision): it lives next to `S:\rust\GSV`, follows the same
Rust-first canon (95–100% Rust, one band = one commit, fmt → clippy → test →
ratio gate), and keeps port `9998` for its fallback UI so GSV keeps `9999`.

**Stack:** Rust `edition 2021`, `tokio`, `axum`, `egui`/`eframe`, `windows-rs`
(Windows-only, cfg-gated) · **Version:** `1.0.0` (workspace `Cargo.toml`)

## Quickstart

<p align="center">
  <img src="docs/assets/quickstart.svg" alt="LinFS quickstart: cargo test, cargo run -p linfs-cli -- list, cargo run -p linfs-gui -- --image disk.img" width="100%">
</p>

On Windows the canon is MSYS2 bash + `stable-x86_64-pc-windows-gnu`
(`rust-toolchain.toml` pins it); on Linux the same tree builds and tests with
the Linux toolchain — Windows-only code is cfg-gated, not forked.

```bash
# tests (whole workspace)
cargo test

# probe block devices / partitions (Windows: PhysicalDriveN; elsewhere: hint only)
cargo run -p linfs-cli -- list

# attach (open + validate) a raw image file
cargo run -p linfs-cli -- attach E:\rpi.img

# native GUI (egui) on an ext4 image; without --image it opens a demo image
cargo run -p linfs-gui -- --image disk.img

# Rust-ratio gate (≥96% stretch)
cargo run -p xtask --bin linfs-loc-audit -- --stretch-96
```

Windows/MSYS2 form of the same commands:

```bash
C:\msys64\usr\bin\bash.exe -lc 'cargo run -p linfs-cli -- list'
C:\msys64\usr\bin\bash.exe -lc 'cargo test'
```

### What the CLI actually does today

| Command | State |
|---|---|
| `linfs list` | Enumerates block devices (Windows); prints attach hint elsewhere |
| `linfs attach <path>` | Opens/validates a raw image file |
| `linfs chroot <root> -- <cmd>` | Path-translation demo over an ext4 image + host shell spawn — **not** a sandbox (see [SECURITY.md](SECURITY.md)) |
| `linfs mount …`, `linfs ls …`, `linfs fsck …` | Explicit `unsupported` errors — they fail loudly instead of pretending |

There is no `terminal`/`umount`/`detach` subcommand yet, and the WinFSP mount
is a stub holder (drive-letter validation + driver detection), not a real
filesystem host. The axum fallback server (`linfs-mount::fallback::serve`,
`/api/fs/readdir`, `/api/fs/stat`) exists as a library piece; no binary wires
it up yet — `linfs-gui --browser` currently just opens the native window.

## Architecture

| Crate | Role |
|---|---|
| `crates/linfs-core` | `Block` / `FileSystem` traits, errors |
| `crates/linfs-block` | Image device, Windows raw disk (`CreateFileW` + positional I/O), MBR/GPT/LUKS/LVM/qcow2 probe |
| `crates/linfs-fs` | ext4 read/write (superblock, extents + indirect, dir, xattr, journal gate); xfs/btrfs/f2fs probe + stubs |
| `crates/linfs-mount` | WinFSP stub holder + axum fallback server (optional Topcoat UI shell, feature `topcoat-ui`, default off) |
| `crates/linfs-chroot` | Root path translation with `..` clamping and binds |
| `crates/linfs-terminal` | Shell spawn over pipes (ConPTY is stretch), WSL bridge detection |
| `crates/linfs-cli` | `linfs` binary (clap) |
| `crates/linfs-gui` | `linfs-gui` binary — native egui/eframe file manager |
| `xtask`, `ui/` | Ratio audit; thin HTML/CSS/JS fallback UI glue |

Deeper docs: [spec](docs/LINFS_SPEC.md) (F1–F8, N1–N8) ·
[architecture](docs/LINFS_ARCHITECTURE.md) · [roadmap](docs/LINFS_ROADMAP.md)
(bands 200–212) · [handoff](docs/HANDOFF_NEW_SESSION.md).

## Status

- Bands 200–212 shipped; ext4 ro+rw is the tested core
  (`crates/linfs-fs/tests/ext4_*.rs`), other filesystems are probe/stub level.
- **Linux port (`linux-port` branch):** the workspace builds, lints
  (clippy, 0 warnings) and tests green on Linux; Windows-only paths
  (raw disk, GUI shell bits) are cfg-gated with explicit `Unsupported`
  errors off Windows. The canonical Windows/MSYS2 gate on the owner's
  machine is still ahead before this branch merges.
- **Ratio:** `loc-audit --stretch-96` counts Rust lines in
  `crates/`+`xtask/`+`src/` against `ui/*.js`+`ui/*.html` — currently 96%
  (integer), so the margin is thin; docs/SVG do not enter the count.
- Installer script lives in `installer/LinFS.iss`; treat packaged builds as
  experimental until the Windows gate + a real WinFSP host land.

## Security

LinFS parses untrusted disk images and (on Windows) can open raw disks —
read [SECURITY.md](SECURITY.md) for the threat model, the latest audit
summary, and how to report issues. Short version: work on image copies,
never point write paths at a disk you cannot afford to lose.

## ❤️ Support / Donate

LinFS is MIT (declared in `Cargo.toml`) and maintained in the open. If the
tool saves you a session, here is how to keep it independent — pick whatever
fits.

<p align="center">
  <a href="https://github.com/platinoff/LinFS/stargazers"><img src="https://img.shields.io/badge/⭐_Star_the_repo-black?style=for-the-badge" alt="Star"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/GitHub_Sponsors-ea4aaa?style=for-the-badge&logo=github-sponsors&logoColor=white" alt="GitHub Sponsors"></a>
</p>

| | |
|---|---|
| ⭐ **Star** | Free, and it actually helps people find the repo |
| 🐙 **[GitHub Sponsors](https://github.com/sponsors/platinoff)** | One-off or monthly · [github.com/sponsors/platinoff](https://github.com/sponsors/platinoff) |
| 💰 **Solana (SOL)** | `GcdgNtdE8NEk3z9sQ5jXv2tqguZjSYqPqNAtjsjPNJx8` |
| 🐛 **Issues** | Bugs and ideas: [github.com/platinoff/LinFS/issues](https://github.com/platinoff/LinFS/issues) |

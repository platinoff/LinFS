# Security Policy — LinFS

## Reporting

- Preferred: GitHub **private vulnerability reporting** on
  [platinoff/LinFS](https://github.com/platinoff/LinFS/security) if enabled,
  otherwise open an issue **without** exploit details and ask for a private
  channel.
- Please include: affected version/commit, platform, and a minimal
  reproduction (a small crafted image is ideal — never attach a real disk
  image with personal data).
- This is a small open-source project maintained in spare time; expect a
  best-effort response, not an SLA.

## Threat model (honest status)

LinFS is a local, single-user tool. The interesting surfaces are:

1. **Untrusted disk images.** ext4/xfs/btrfs/f2fs, partition-table and
   container parsers consume attacker-controlled bytes. Parsers are written
   to be fallible (`Result` + corruption errors, fail-closed on out-of-bounds
   structures), but they have **not** had a dedicated fuzzing campaign yet —
   treat opening hostile images as experimental and do it on copies.
2. **Raw disk access (Windows).** `WinDevice` opens the target with
   read+write access. There is no built-in "never write to the system disk"
   guard in the CLI today; the operator is responsible for the target path.
   Recommendation for a future band: read-only open by default, explicit
   opt-in for write, and a system-disk refusal.
3. **Fallback HTTP server.** `linfs-mount::fallback::serve` exposes read-only
   `GET /api/fs/readdir` and `GET /api/fs/stat` with **no authentication**;
   the bind address is chosen by the caller and no binary wires it up yet.
   Before wiring it into a binary: bind loopback only and add a per-session
   token. Do not expose it on a LAN as-is.
4. **`chroot` is not isolation.** `linfs chroot` translates paths for display
   and spawns the command in the **host** shell (`cmd.exe`/`sh`). It provides
   no sandboxing; only run commands you would run directly.
5. **Shell spawn.** `linfs-terminal` runs a caller-supplied shell string —
   by design for a local terminal, never feed it untrusted input.

## Audit summary — 2026-12-18 (Linux port branch)

- `cargo deny check advisories` (cargo-audit not installed on the audit
  host): **no known vulnerabilities, no yanked crates, no unsound
  advisories.** Four *unmaintained* transitive crates are flagged, all via
  the GUI stack: `ttf-parser` (RUSTSEC-2026-0192, under
  `owned_ttf_parser 0.25.3` ← `ab_glyph 0.2.33`), and `zvariant`,
  `zvariant_derive`, `zbus_names` (RUSTSEC-2026-0370/0371/0372, under
  `zbus` ← `ashpd` ← `rfd` ← `linfs-gui`). `owned_ttf_parser` itself is at
  the un-yanked 0.25.3. No safe upgrade exists upstream yet; re-check when
  `rfd`/`egui` move.
  Update 2026-12-27 (T8, cargo-deny 0.22.3): `deny.toml` now pins
  `advisories.unmaintained = "all"` and `unsound = "all"` explicitly
  (0.22.0 narrowed the defaults to `workspace`). Per-graph
  `cargo deny --target <triple> check advisories` surfaces exactly the
  four unmaintained findings above on the linux-gnu graph
  (`ttf-parser` RUSTSEC-2026-0192, `zvariant` RUSTSEC-2026-0370,
  `zbus_names` RUSTSEC-2026-0371, `zvariant_derive` RUSTSEC-2026-0372)
  and one (`ttf-parser`) on windows-gnu; before the pin the empty
  `[advisories]` reported none of them. No unsound advisories on
  either graph. The linux-gnu graph also carries one vulnerability
  finding that predates the pin: `zbus 4.4.0` RUSTSEC-2026-0724 (via
  `ashpd 0.8.2` ← `rfd` ← `linfs-gui`; no dependent allows updating
  past it yet) — a radar item for a future dep band, not hidden by
  this pin. Warn-only radar run: add `-W unmaintained` (windows-gnu
  then exits 0; linux-gnu still fails on the zbus vulnerability).
  The gate deny step remains licenses/bans only, so gate blocking is
  unchanged.
- Secret scan of the tracked tree: no credentials, keys or `.env` files;
  `.gitignore` covers `.env*`, `*.pem`, `*.key`, `data/*`.
- `unsafe`: confined to the Windows raw-disk FFI in
  `crates/linfs-block/src/win.rs` (5 sites, cfg-gated to Windows).
- `unwrap`/`expect`: ~109 sites total, roughly half in tests; the rest are
  mostly GUI/chroot plumbing. Guest-data parsers should keep trending to
  `Result` — a parser-focused unwrap sweep is a recommended future band.
- No `deny.toml`/`audit` CI job exists yet (the old README claimed one; it
  was removed from the README until it is real). Recommended: add
  `cargo deny check advisories` to CI with the unmaintained list above as
  explicit, dated ignores.
- License is declared MIT in `Cargo.toml`, but no `LICENSE` file is in the
  tree yet — owner to add the canonical text.

## Supported versions

Only the latest commit on the default branch is supported. The
`linux-port` branch is pre-merge until the canonical Windows/MSYS2 gate
passes on the owner's machine.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.

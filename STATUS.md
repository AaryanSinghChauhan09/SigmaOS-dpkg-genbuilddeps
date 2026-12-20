# STATUS — SigmaOS-dpkg-genbuilddeps

- **State:** Implemented, verified.
- **Verification:** 13/13 differential cases byte-identical vs devscripts
  `dpkg-genbuilddeps` (help/version/rules/build-essential gates,
  set -e 127 quirk, bash line-number diagnostics); `cargo test` green;
  clippy `-D warnings` clean; `cargo fmt` clean.
- **Provides:** `dpkg-genbuilddeps`, `sigmaos-dpkg-genbuilddeps`.
- **Depends on:** system `dpkg`, `dpkg-depcheck` (final delegation).
- **Agent rules:** see AGENTS.md.

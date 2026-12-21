# STATUS — SigmaOS-dpkg-genbuilddeps

- **State:** Implemented, verified.
- **Verification:** 13/13 differential cases byte-identical vs devscripts
  `dpkg-genbuilddeps` (help/version/rules/build-essential gates,
  set -e 127 quirk, bash line-number diagnostics); `cargo test` green;
  clippy `-D warnings` clean; `cargo fmt` clean.
- **Provides:** `dpkg-genbuilddeps`, `sigmaos-dpkg-genbuilddeps`.
- **Depends on:** system `dpkg`, `dpkg-depcheck` (final delegation).
- **Agent rules:** see AGENTS.md.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->

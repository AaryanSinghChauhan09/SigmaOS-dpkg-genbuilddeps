# STATUS — SigmaOS-dpkg-genbuilddeps

- **State:** Implemented, verified.
- **Verification:** 13/13 differential cases byte-identical vs devscripts
  `dpkg-genbuilddeps` (help/version/rules/build-essential gates,
  set -e 127 quirk, bash line-number diagnostics); `cargo test` green;
  clippy `-D warnings` clean; `cargo fmt` clean.
- **Provides:** dpkg-genbuilddeps, sigmaos-dpkg-genbuilddeps
- **Depends on:** system `dpkg`, `dpkg-depcheck` (final delegation).
- **Agent rules:** see AGENTS.md.

### Debian-Track Readiness (Debian/Mint-style stability)

1. **dpkg parity** — this is a `dpkg-dev`/`debhelper`-family tool; keep
   semantics aligned with Debian trixie's `dpkg` so packages built for
   `trixie-sigmaos` remain installable by stock `dpkg`.
2. **Verification** — validate generated control fields and build
   artifacts with `dpkg-deb --info`/`lintian` in CI.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->

# STATUS — SigmaOS-dpkg-genbuilddeps

- **State:** Implemented, verified.
- **Verification:** re-verified byte-identical vs devscripts 2.26.18
  `dpkg-genbuilddeps.sh` across ~15 stubbed scenarios (help/version exit
  codes, rules/build-essential gates, depcheck arg pass-through, exit-3
  propagation, command-not-found 127 + bash line-number diagnostics,
  argv[0]-dependent messages). Fixed two real divergences: `--help` and
  `--version` now exit 0 like upstream `exit 0` (were 1). `cargo test`
  5/5 green; clippy `-D warnings` clean; `cargo fmt` clean.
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

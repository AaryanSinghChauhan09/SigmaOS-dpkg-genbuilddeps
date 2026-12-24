# Changelog

## Unreleased

### Changed

- Port dpkg-genbuilddeps from devscripts to Rust (2026-12-20, `068cdc4`)
- Fix `--help`/`--version` exit codes to match upstream `exit 0`
  (verified byte-identical vs devscripts 2.26.18 `dpkg-genbuilddeps.sh`)

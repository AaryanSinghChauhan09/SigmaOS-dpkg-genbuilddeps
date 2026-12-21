# SigmaOS-dpkg-genbuilddeps

`dpkg-genbuilddeps`-compatible wrapper that builds a source package and
generates its build dependencies via `dpkg-depcheck`, implemented in Rust
as a SigmaOS component.

## Behavior

Byte-identical to the reference implementation, including quirks:

- `-h`/`--help` and `-v`/`--version` recognized only as `$1`; both exit
  nonzero (help → 1)
- `--version` runs `dpkg-depcheck --version`; under `set -e` a missing or
  failing `dpkg-depcheck` aborts with status 127/its own code before the
  script's `exit 1`
- Requires an executable `debian/rules` (`[ -x ]` semantics — directories
  count)
- Requires `dpkg -L build-essential` to succeed
- Delegates to `dpkg-depcheck -b dpkg-buildpackage -us -uc -b "$@"`;
  missing binary reproduces bash's `$0: line N: ... command not found`
  diagnostics (lines 21 and 41)

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

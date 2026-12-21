# SigmaOS-dpkg-genbuilddeps

`SigmaOS-dpkg-genbuilddeps` is a faithful Rust port of the
`dpkg-genbuilddeps` bash wrapper from the Debian `devscripts`
package: it resolves a package's build dependencies and prints them
in `dpkg-gencontrol`-compatible form.

## What it does

`dpkg-genbuilddeps [options]` shells out to `dpkg-depcheck` to
compute missing build dependencies for the source tree in the
current directory.

Supported surface:

- **dpkg-depcheck delegation** — inherited stdio, exit-code and
  signal propagation, `command not found` → exit 127 parity.
- **`set -e` quirks** — early-exit behaviour of the reference bash
  script replicated exactly.
- **CLI** — `-b/--builddir`, `-h/--help`, `-L/--check-only`,
  `-v/--version` plus long forms.
- **Diagnostics** — byte-identical stdout/stderr and exit codes vs
  devscripts 2.23.7.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-dep3changelog](https://github.com/AaryanSinghChauhan09/SigmaOS-dep3changelog) —
  sibling devscripts DEP3 header tool
- [SigmaOS-diff2patches](https://github.com/AaryanSinghChauhan09/SigmaOS-diff2patches) —
  sibling devscripts patch-archive tool
- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet
  connector and registry

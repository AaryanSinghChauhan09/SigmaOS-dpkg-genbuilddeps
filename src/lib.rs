//! dpkg-genbuilddeps-compatible wrapper — a faithful port of the
//! devscripts bash script, including its `set -e` exit-code quirks.

use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};

fn progname(argv0: &str) -> &str {
    argv0.rsplit('/').next().unwrap_or(argv0)
}

/// Spawn `dpkg-depcheck` with inherited stdio.
/// Returns Ok(exit_code) if the program ran, Err(()) if it could not
/// be executed (bash reports `command not found`, exit 127).
fn run_depcheck(args: &[String]) -> Result<i32, ()> {
    match Command::new("dpkg-depcheck")
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
    {
        Ok(s) => Ok(s.code().unwrap_or(128 + s.signal().unwrap_or(0))),
        Err(_) => Err(()),
    }
}

/// Bash's `cmd: command not found` diagnostic uses $0 and the line
/// number of the failed command in the script.
fn cmd_not_found(prog: &str, line: u32) {
    let _ = writeln!(
        io::stderr(),
        "{}: line {}: dpkg-depcheck: command not found",
        prog,
        line
    );
}

/// Run dpkg-genbuilddeps; returns process exit code. `prog` is argv[0]
/// verbatim (the reference prints `$0` in bash diagnostics and
/// `${0##*/}` in its own messages).
pub fn run(args: &[String], prog: &str) -> i32 {
    let name = progname(prog);
    let first = args.first().map(|s| s.as_str()).unwrap_or("");

    if !args.is_empty() {
        match first {
            "-h" | "--help" => {
                print!(
                    "Usage: {} [options] [<arg> ...]\nBuild package and generate build dependencies.\nAll args are passed to dpkg-buildpackage.\nOptions:\n   -h, --help     This help\n   -v, --version  Report version and exit\n",
                    name
                );
                return 1;
            }
            "-v" | "--version" => {
                println!("{} wrapper for dpkg-depcheck:", name);
                // `set -e`: a failing dpkg-depcheck aborts with its own
                // status before `exit 1` is reached.
                match run_depcheck(&["--version".to_string()]) {
                    Ok(0) => return 1,
                    Ok(code) => return code,
                    Err(()) => {
                        cmd_not_found(prog, 21);
                        return 127;
                    }
                }
            }
            _ => {}
        }
    }

    // `[ -x debian/rules ]` — true for any executable/searchable
    // file type, including directories.
    let rules_ok = fs::metadata(Path::new("debian/rules"))
        .map(|m| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                m.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        })
        .unwrap_or(false);
    if !rules_ok {
        let _ = writeln!(
            io::stderr(),
            "{} must be run in the source package directory",
            name
        );
        return 1;
    }

    // `dpkg -L build-essential > /dev/null 2>&1`
    let dpkg_ok = Command::new("dpkg")
        .args(["-L", "build-essential"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !dpkg_ok {
        let joined = args.join(" ");
        let _ = writeln!(
            io::stderr(),
            "You must have the build-essential package installed to use {}",
            name
        );
        let _ = writeln!(
            io::stderr(),
            "You can try running the dpkg-depcheck program directly as:"
        );
        let _ = writeln!(
            io::stderr(),
            "dpkg-depcheck --all dpkg-buildpackage -us -uc -b {}",
            joined
        );
        return 1;
    }

    let _ = writeln!(
        io::stderr(),
        "Warning: if this program hangs, kill it and read the manpage!"
    );

    // dpkg-depcheck -b dpkg-buildpackage -us -uc -b "$@"
    let mut dep_args: Vec<String> = ["-b", "dpkg-buildpackage", "-us", "-uc", "-b"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    dep_args.extend(args.iter().cloned());
    match run_depcheck(&dep_args) {
        Ok(code) => code,
        Err(()) => {
            cmd_not_found(prog, 41);
            127
        }
    }
}

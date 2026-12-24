//! AAA integration tests for SigmaOS-dpkg-genbuilddeps.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_dpkg-genbuilddeps"))
}

fn fixture(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("gbd-test-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("debian")).unwrap();
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (String, i32) {
    let out = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    // Normalize argv[0] path in bash-style diagnostics.
    let s = s.replace(&bin().to_string_lossy().to_string(), "PROG");
    (s, out.status.code().unwrap_or(-1))
}

#[test]
fn help_exits_zero() {
    let d = fixture("help");
    let (out, rc) = run(&d, &["-h"]);
    assert!(out.starts_with("Usage: dpkg-genbuilddeps"));
    assert_eq!(rc, 0);
}

#[test]
fn version_reports_wrapper() {
    let d = fixture("version");
    let (out, rc) = run(&d, &["--version"]);
    assert!(out.contains("dpkg-genbuilddeps wrapper for dpkg-depcheck:"));
    // dpkg-depcheck absent → bash-style 127; present and healthy → 0.
    assert!(matches!(rc, 0 | 127));
}

#[test]
fn missing_rules_dir() {
    let dir = env::temp_dir().join(format!("gbd-norules-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (out, rc) = run(&dir, &[]);
    assert_eq!(
        out,
        "dpkg-genbuilddeps must be run in the source package directory\n"
    );
    assert_eq!(rc, 1);
}

#[test]
fn non_executable_rules_rejected() {
    let d = fixture("noexec");
    fs::write(d.join("debian/rules"), "#!/bin/sh\n").unwrap();
    let (out, rc) = run(&d, &[]);
    assert_eq!(
        out,
        "dpkg-genbuilddeps must be run in the source package directory\n"
    );
    assert_eq!(rc, 1);
}

#[test]
fn executable_rules_dir_accepted() {
    // `[ -x debian/rules ]` is true for a directory.
    let d = fixture("rulesdir");
    fs::create_dir_all(d.join("debian/rules")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = fs::metadata(d.join("debian/rules")).unwrap().permissions();
        p.set_mode(0o755);
        fs::set_permissions(d.join("debian/rules"), p).unwrap();
    }
    let (out, rc) = run(&d, &[]);
    // Reaches the dpkg-depcheck stage (absent → 127) with warning.
    assert!(out.contains("Warning: if this program hangs"));
    assert!(rc == 127 || rc == 0);
}

mod common;

use common::{fixture, run_cli};

#[test]
fn css_writes_minified_output_and_creates_parent_dir() {
    let dir = fixture("cli", &[("in.css", ".a { b: c; }\n")]);
    let output = dir.join("out/deep/x.css");
    let (code, stdout, stderr) = run_cli(&[
        "css",
        dir.join("in.css").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_eq!((code, stderr.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(&output).unwrap(), ".a{b:c}");
    assert!(stdout.contains("(7 bytes)"), "{stdout}");
}

#[test]
fn no_minify_keeps_formatting() {
    let dir = fixture("cli", &[("in.css", ".a {\n  b: c;\n}\n")]);
    let output = dir.join("x.css");
    let (code, _, _) = run_cli(&[
        "css",
        dir.join("in.css").to_str().unwrap(),
        "--no-minify",
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(std::fs::read_to_string(&output).unwrap().contains('\n'));
}

#[test]
fn missing_entry_returns_1_with_error() {
    let dir = fixture("cli", &[]);
    let (code, _, stderr) = run_cli(&[
        "css",
        dir.join("nope.css").to_str().unwrap(),
        "-o",
        dir.join("x.css").to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    assert!(stderr.starts_with("error: "), "{stderr}");
    assert!(stderr.contains("file not found"), "{stderr}");
    assert!(!dir.join("x.css").exists());
}

#[test]
fn refuses_to_overwrite_entry() {
    let dir = fixture("cli", &[("in.css", ".a { b: c; }\n")]);
    let entry = dir.join("in.css");
    let same = dir.join("./in.css");
    let (code, _, stderr) =
        run_cli(&["css", entry.to_str().unwrap(), "-o", same.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(
        stderr.contains("output would overwrite the entry file"),
        "{stderr}"
    );
    assert_eq!(std::fs::read_to_string(&entry).unwrap(), ".a { b: c; }\n");
}

#[test]
fn warnings_go_to_stderr_and_exit_is_0() {
    let dir = fixture(
        "cli",
        &[("in.css", "@import url(https://example.org/a.css);")],
    );
    let (code, _, stderr) = run_cli(&[
        "css",
        dir.join("in.css").to_str().unwrap(),
        "-o",
        dir.join("x.css").to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(stderr.starts_with("warning: "), "{stderr}");
}

#[test]
fn usage_errors_return_2() {
    for args in [
        &[][..],
        &["css"],
        &["css", "a.css"],
        &["css", "a.css", "-o"],
        &["css", "a.css", "-o", "b.css", "--unknown"],
        &["nope"],
    ] {
        let (code, _, stderr) = run_cli(args);
        assert_eq!(code, 2, "{args:?}");
        assert!(stderr.contains("Usage"), "{args:?}");
    }
}

#[test]
fn version_and_help() {
    assert_eq!(
        run_cli(&["--version"]),
        (
            0,
            concat!("aurora ", env!("CARGO_PKG_VERSION"), "\n").into(),
            "".into()
        )
    );
    let (code, stdout, _) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("css") && stdout.contains("serve"));
}

#[cfg(unix)]
#[test]
fn refuses_to_overwrite_entry_through_a_hard_link() {
    let dir = fixture("cli", &[("in.css", ".a { b: c; }\n")]);
    let (entry, link) = (dir.join("in.css"), dir.join("link.css"));
    std::fs::hard_link(&entry, &link).unwrap();
    let (code, _, stderr) =
        run_cli(&["css", entry.to_str().unwrap(), "-o", link.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(
        stderr.contains("output would overwrite the entry file"),
        "{stderr}"
    );
    assert_eq!(std::fs::read_to_string(&entry).unwrap(), ".a { b: c; }\n");
}

#[test]
fn refuses_to_overwrite_an_imported_file() {
    let dir = fixture(
        "cli",
        &[
            ("in.css", "@import 'part.css';"),
            ("part.css", ".a { b: c; }\n"),
        ],
    );
    let part = dir.join("part.css");
    let (code, _, stderr) = run_cli(&[
        "css",
        dir.join("in.css").to_str().unwrap(),
        "-o",
        part.to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    assert!(
        stderr.contains("output would overwrite an imported file"),
        "{stderr}"
    );
    assert_eq!(std::fs::read_to_string(&part).unwrap(), ".a { b: c; }\n");
}

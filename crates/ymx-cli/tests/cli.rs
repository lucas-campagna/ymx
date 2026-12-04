//! End-to-end integration tests for the `ymx` binary (milestone 1.10, task 4).
//!
//! These spawn the compiled binary via [`std::process::Command`] and assert
//! on the captured stdout / stderr / exit code — the reason the emit shape
//! needs driven here rather than at the `run::run` unit level is that in-unit
//! capture of `println!`/`eprintln!` output races on the shared process
//! stdout handle. Each scenario writes a small YMX project into a fresh
//! temp directory and invokes the binary by absolute path.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use yaml_rust2::{Yaml, YamlLoader};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Unique-per-test temp directory; removed on drop (best effort).
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "ymx_cli_int_test_{}_{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(path, contents).expect("write file");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Invoke the binary with `args` (no program name). The temp dir's path is
/// **not** prepended — callers pass exactly the argv shape they want.
fn ymx(args: &[&str]) -> (std::process::Output, PathBuf) {
    let bin = env!("CARGO_BIN_EXE_ymx");
    let output = Command::new(bin)
        .args(args)
        .output()
        .expect("spawn ymx binary");
    (output, PathBuf::from(bin))
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

#[test]
fn compile_success_emits_pretty_json_to_stdout() {
    let dir = TempDir::new();
    dir.write("main.yml", "x: 1\nmain:\n  a: 2\n  b: 3\n");

    let out = ymx(&[dir.path().join("main.yml").to_str().unwrap()]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    let stdout = stdout(&out.0);
    // JSON is pretty-printed by default (milestone 1.23)
    assert!(stdout.contains('\n'), "pretty JSON by default: {stdout}");
    assert!(stdout.contains("\"a\":"), "pretty: {stdout}");
    assert!(stdout.contains("\"b\":"), "pretty: {stdout}");
}

#[test]
fn pretty_flag_is_accepted_and_json_is_pretty_by_default() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  a: 2\n  b: 3\n");

    let path = dir.path().join("main.yml").to_string_lossy().to_string();
    let default = ymx(&[&path]);
    let pretty = ymx(&["--pretty", &path]);
    assert!(default.0.status.success(), "stderr: {}", stderr(&default.0));
    assert!(pretty.0.status.success(), "stderr: {}", stderr(&pretty.0));
    assert_eq!(
        stdout(&pretty.0),
        stdout(&default.0),
        "--pretty is redundant because JSON is already pretty by default"
    );
    assert!(
        stdout(&pretty.0).contains('\n'),
        "pretty JSON: {}",
        stdout(&pretty.0)
    );
}

#[test]
fn output_file_is_written_on_success() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 7\n");
    let out_path = dir.path().join("out.json");

    let result = ymx(&[
        "--output",
        out_path.to_str().unwrap(),
        dir.path().join("main.yml").to_str().unwrap(),
    ]);
    assert!(result.0.status.success(), "stderr: {}", stderr(&result.0));
    assert!(out_path.exists(), "output file created on success");
    let written = fs::read_to_string(&out_path).unwrap();
    assert_eq!(written, "7");
    // stdout is empty when --output is used.
    assert_eq!(stdout(&result.0), "", "no stdout when --output is set");
}

#[test]
fn output_file_not_created_on_compile_error() {
    let dir = TempDir::new();
    dir.write("other.yml", "other: 1\n");
    let out_path = dir.path().join("out.json");

    let result = ymx(&[
        "--output",
        out_path.to_str().unwrap(),
        dir.path().join("other.yml").to_str().unwrap(),
    ]);
    assert!(!result.0.status.success(), "non-zero exit on E002");
    assert!(!out_path.exists(), "no output file on diagnostic");
    let stderr = stderr(&result.0);
    assert!(stderr.contains("E002"), "stderr renders E002: {stderr}");
    assert_eq!(stdout(&result.0), "", "no stdout on diagnostic");
}

#[test]
fn output_file_not_created_on_load_error() {
    let dir = TempDir::new();
    dir.write("bad.yml", "a: 1\n---\nb: 2\n");
    let out_path = dir.path().join("out.json");

    let result = ymx(&[
        "--output",
        out_path.to_str().unwrap(),
        dir.path().join("bad.yml").to_str().unwrap(),
    ]);
    assert!(!result.0.status.success(), "non-zero exit on load error");
    assert!(!out_path.exists(), "no output file on load error");
    assert!(stderr(&result.0).contains("E001"), "stderr renders E001");
}

#[test]
fn format_diagnostics_on_success_emits_empty_stdout_exit_zero() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");

    let out = ymx(&[
        "--format",
        "diagnostics",
        dir.path().join("main.yml").to_str().unwrap(),
    ]);
    assert!(out.0.status.success(), "exit 0 on success");
    assert_eq!(
        stdout(&out.0),
        "",
        "empty stdout under --format diagnostics"
    );
    assert_eq!(stderr(&out.0), "", "no stderr on success");
}

#[test]
fn format_diagnostics_on_compile_error_renders_diagnostic_to_stderr() {
    let dir = TempDir::new();
    dir.write("other.yml", "other: 1\n");

    let out = ymx(&[
        "--format",
        "diagnostics",
        dir.path().join("other.yml").to_str().unwrap(),
    ]);
    assert!(!out.0.status.success(), "non-zero exit on E002");
    assert_eq!(stdout(&out.0), "", "no stdout on diagnostic");
    assert!(
        stderr(&out.0).contains("E002"),
        "stderr renders E002: {}",
        stderr(&out.0)
    );
}

#[test]
fn format_accepts_json_pdf_diagnostics_and_rejects_removed_formats() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  from: <p>\n  children: YMX CLI PDF\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    for fmt in ["json", "diagnostics", "pdf"] {
        let out = ymx(&["-f", fmt, &path]);
        assert_eq!(
            out.0.status.code(),
            Some(0),
            "-f {fmt} should be accepted\nstderr: {}\nstdout bytes: {}",
            stderr(&out.0),
            out.0.stdout.len()
        );
        if fmt == "diagnostics" {
            assert_eq!(out.0.stdout, b"", "diagnostics format has empty stdout");
        } else if fmt == "pdf" {
            assert!(
                out.0.stdout.starts_with(b"%PDF-"),
                "PDF format should emit a PDF document"
            );
        } else {
            serde_json::from_slice::<serde_json::Value>(&out.0.stdout)
                .expect("json format should emit valid JSON");
        }
    }

    for fmt in ["auto", "compact", "html", "yaml"] {
        let out = ymx(&["-f", fmt, &path]);
        assert_eq!(
            out.0.status.code(),
            Some(2),
            "-f {fmt} should be a usage error"
        );
        assert_eq!(stdout(&out.0), "", "no output for rejected format {fmt}");
        let err = stderr(&out.0);
        assert!(
            err.contains(fmt) && err.contains("json`, `yml`, `pdf`, or `diagnostics"),
            "stderr should name the rejected and accepted formats: {err}"
        );
    }
}

#[test]
fn auto_format_renders_explicit_literal_html_tags() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  <a>: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let out = ymx(&[&path]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "<a>1</a>");
    assert_eq!(stderr(&out.0), "");
}

#[test]
fn auto_format_keeps_ordinary_values_as_pretty_json() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  a: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let out = ymx(&[&path]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    let json: serde_json::Value =
        serde_json::from_slice(&out.0.stdout).expect("default output should be JSON");
    assert_eq!(json, serde_json::json!({"a": 1}));
    assert!(
        stdout(&out.0).contains('\n'),
        "JSON remains pretty by default"
    );
}

#[test]
fn auto_format_detects_tags_recursively_but_not_tag_like_strings() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  items:\n    - text\n    - <a>: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let nested_tag = ymx(&[&path]);
    assert!(
        nested_tag.0.status.success(),
        "stderr: {}",
        stderr(&nested_tag.0)
    );
    assert_eq!(stdout(&nested_tag.0), "text<a>1</a>");

    dir.write("main.yml", "main: \"<a>\"\n");
    let ordinary_string = ymx(&[&path]);
    assert!(
        ordinary_string.0.status.success(),
        "stderr: {}",
        stderr(&ordinary_string.0)
    );
    assert_eq!(stdout(&ordinary_string.0), "\"<a>\"");
}

#[test]
fn explicit_json_and_yml_formats_keep_literal_tags_structured() {
    let dir = TempDir::new();
    dir.write("main.yml", "main:\n  <a>: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let json = ymx(&["-f", "json", &path]);
    assert!(json.0.status.success(), "stderr: {}", stderr(&json.0));
    let json_value: serde_json::Value =
        serde_json::from_slice(&json.0.stdout).expect("explicit JSON output");
    assert_eq!(
        json_value,
        serde_json::json!({"from": "<a>", "children": 1})
    );

    let yml = ymx(&["-f", "yml", &path]);
    assert!(yml.0.status.success(), "stderr: {}", stderr(&yml.0));
    let documents = YamlLoader::load_from_str(&stdout(&yml.0)).expect("explicit YAML output");
    let Yaml::Hash(fields) = &documents[0] else {
        panic!("tagged YAML output should remain a mapping");
    };
    assert_eq!(
        fields.get(&Yaml::String("from".into())),
        Some(&Yaml::String("<a>".into()))
    );
    assert_eq!(
        fields.get(&Yaml::String("children".into())),
        Some(&Yaml::Integer(1))
    );
}

#[test]
fn format_yml_preserves_insertion_order_and_scalar_types() {
    let dir = TempDir::new();
    dir.write(
        "main.yml",
        "main:\n  second: 2\n  first: \"3\"\n  float: 2.0\n  flag: true\n  nothing: null\n  items:\n    - 1\n    - \"false\"\n",
    );
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let out = ymx(&["-f", "yml", &path]);
    assert_eq!(out.0.status.code(), Some(0), "stderr: {}", stderr(&out.0));
    let rendered = stdout(&out.0);
    assert_eq!(
        rendered,
        "---\nsecond: 2\nfirst: \"3\"\nfloat: 2.0\nflag: true\nnothing: ~\nitems:\n  - 1\n  - \"false\""
    );

    let documents = YamlLoader::load_from_str(&rendered).expect("valid YAML output");
    assert_eq!(documents.len(), 1);
    let Yaml::Hash(fields) = &documents[0] else {
        panic!("YAML output should be a mapping");
    };
    let keys: Vec<&str> = fields
        .keys()
        .map(|key| match key {
            Yaml::String(key) => key.as_str(),
            other => panic!("expected string object key, got {other:?}"),
        })
        .collect();
    assert_eq!(
        keys,
        vec!["second", "first", "float", "flag", "nothing", "items"]
    );
    assert_eq!(
        fields.get(&Yaml::String("second".into())),
        Some(&Yaml::Integer(2))
    );
    assert_eq!(
        fields.get(&Yaml::String("first".into())),
        Some(&Yaml::String("3".into()))
    );
    assert_eq!(
        fields.get(&Yaml::String("float".into())),
        Some(&Yaml::Real("2.0".into()))
    );
    assert_eq!(
        fields.get(&Yaml::String("flag".into())),
        Some(&Yaml::Boolean(true))
    );
    assert_eq!(
        fields.get(&Yaml::String("nothing".into())),
        Some(&Yaml::Null)
    );
    assert_eq!(
        fields.get(&Yaml::String("items".into())),
        Some(&Yaml::Array(vec![
            Yaml::Integer(1),
            Yaml::String("false".into())
        ]))
    );

    let output_path = dir.path().join("result.txt").to_string_lossy().to_string();
    let file_out = ymx(&["-f", "yml", "--output", &output_path, &path]);
    assert_eq!(
        file_out.0.status.code(),
        Some(0),
        "stderr: {}",
        stderr(&file_out.0)
    );
    assert_eq!(stdout(&file_out.0), "", "no stdout when --output is set");
    assert_eq!(
        fs::read_to_string(output_path).expect("YAML output file"),
        rendered
    );
}

#[test]
fn entry_flag_selects_component() {
    let dir = TempDir::new();
    dir.write("a/b.yml", "x: 7\n");
    dir.write("main.yml", "main: 0\n");

    // NEW: positional is the entry file (a/b.yml); --entry is bare component "x"
    let out = ymx(&["--entry", "x", dir.path().join("a/b.yml").to_str().unwrap()]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0).trim_end(), "7");
}

#[test]
fn test_flag_runs_inline_tests_and_exits_zero_on_pass() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n_test:\n  main: 1\n");

    let out = ymx(&["--test", dir.path().join("main.yml").to_str().unwrap()]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    let stdout = stdout(&out.0);
    assert!(stdout.contains("PASS main"), "stdout: {stdout}");
    assert!(!stdout.contains("FAIL"), "no failures: {stdout}");
}

#[test]
fn test_flag_exits_nonzero_on_failure() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n_test:\n  main: 2\n");

    let out = ymx(&["--test", dir.path().join("main.yml").to_str().unwrap()]);
    assert!(!out.0.status.success(), "non-zero exit on failing test");
    let stdout = stdout(&out.0);
    assert!(stdout.contains("FAIL main"), "stdout: {stdout}");
    assert!(stdout.contains("expected"), "diff present: {stdout}");
    assert!(stdout.contains("actual"), "diff present: {stdout}");
}

#[test]
fn test_flag_does_not_emit_json() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n_test:\n  main: 1\n");

    let out = ymx(&["--test", dir.path().join("main.yml").to_str().unwrap()]);
    assert!(out.0.status.success(), "stderr: {}", stderr(&out.0));
    let stdout = stdout(&out.0);
    // Compile success would normally print a JSON value; under --test we
    // must emit only PASS/FAIL lines, never JSON. A leading `{"` is the
    // simplest JSON-object tell; a `_test` `main: 1` value renders as `1`,
    // so this also confirms the value didn't leak to stdout.
    assert!(
        !stdout.starts_with("{\""),
        "no JSON object under --test: {stdout}"
    );
    assert!(
        !stdout.starts_with('['),
        "no JSON array under --test: {stdout}"
    );
}

#[test]
fn no_args_shows_help() {
    let out = ymx(&[]);
    assert!(out.0.status.success(), "exit 0 on no args");
    assert!(
        stdout(&out.0).contains("Usage: ymx"),
        "stdout: {}",
        stdout(&out.0)
    );
}

#[test]
fn unknown_flag_is_usage_error() {
    let out = ymx(&["--bogus", "/tmp/main.yml"]);
    assert!(!out.0.status.success(), "non-zero exit on unknown flag");
    assert!(
        stderr(&out.0).contains("unknown flag"),
        "stderr: {}",
        stderr(&out.0)
    );
}

#[test]
fn help_flag_exits_zero() {
    // Task 6: `--help` / `-h` print the manual page to stdout and exit 0.
    // Assert the exit code is exactly 0 (not just `.success()`) and that the
    // manual page lists every long flag.
    const EXPECTED_FLAGS: &[&str] = &[
        "--entry",
        "--max-depth",
        "--pretty",
        "--format",
        "--output",
        "--test",
        "--help",
        "-h",
    ];

    for arg in ["--help", "-h"] {
        let out = ymx(&[arg]);
        assert_eq!(out.0.status.code(), Some(0), "exit 0 on {arg}");
        let stdout = stdout(&out.0);
        assert!(!stdout.is_empty(), "{arg} must print the manual page");
        for flag in EXPECTED_FLAGS {
            assert!(
                stdout.contains(flag),
                "{arg}: manual page missing flag `{flag}`\n--- stdout ---\n{stdout}"
            );
        }
        // Defaults documented inline.
        assert!(
            stdout.contains("default: main"),
            "{arg}: must document main default"
        );
        assert!(
            stdout.contains("256"),
            "{arg}: must document 256 max-depth default"
        );
        assert!(
            stdout.contains("ymx lint <path>"),
            "{arg}: must document the lint subcommand"
        );
        assert!(
            stdout.contains("json, yml, pdf, diagnostics"),
            "{arg}: must list the supported compile output formats"
        );
        assert!(
            stdout.contains("HTML for explicit tags"),
            "{arg}: must explain automatic HTML output for explicit tags"
        );
        assert!(
            stdout.contains("already the default for JSON"),
            "{arg}: must describe --pretty accurately"
        );
        assert!(
            !stdout.contains("compact"),
            "{arg}: must not advertise compact output"
        );
        // No diagnostics on --help — stderr is empty.
        assert_eq!(stderr(&out.0), "", "{arg}: stderr must be empty");
    }
}

// ---------------------------------------------------------------------------
// Task 5 — exit-code matrix. Locks the contract: 0 success, 1 runtime
// diagnostic / test failure, 2 usage (arg-parse) error. Each row asserts the
// raw OS exit code via `status.code()` (not just `.success()`) so the specific
// non-zero value is pinned, not merely "non-zero".
// ---------------------------------------------------------------------------

/// Assert the raw exit code of a binary run; surfaces stdout/stderr for
/// triage on failure.
fn assert_exit(args: &[&str], expected: i32) {
    let out = ymx(args);
    let got = out.0.status.code();
    if got != Some(expected) {
        panic!(
            "exit code: expected {expected}, got {got:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            stdout(&out.0),
            stderr(&out.0)
        );
    }
}

#[test]
fn exit_code_success_compile_json_is_zero() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(&[dir.path().join("main.yml").to_str().unwrap()], 0);
}

#[test]
fn exit_code_success_format_diagnostics_is_zero() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(
        &[
            "--format",
            "diagnostics",
            dir.path().join("main.yml").to_str().unwrap(),
        ],
        0,
    );
}

#[test]
fn exit_code_success_test_run_all_passed_is_zero() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n_test:\n  main: 1\n");
    assert_exit(
        &["--test", dir.path().join("main.yml").to_str().unwrap()],
        0,
    );
}

#[test]
fn exit_code_success_test_no_blocks_is_zero_noop_success() {
    // No `_test` blocks exist: parse_tests returns Ok(empty), run_tests
    // returns an empty Vec. `passed == total == 0` is a no-op success (NOT
    // a diagnostic). This locks the matrix row "no-op --test success → 0".
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(
        &["--test", dir.path().join("main.yml").to_str().unwrap()],
        0,
    );
}

#[test]
fn exit_code_test_failure_is_one() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n_test:\n  main: 2\n");
    assert_exit(
        &["--test", dir.path().join("main.yml").to_str().unwrap()],
        1,
    );
}

#[test]
fn exit_code_test_malformed_block_is_one() {
    // A B mapping with both `result` and `error` is malformed (`E010`) at
    // `parse_tests`; the CLI renders the diagnostic to stderr and exits 1.
    let dir = TempDir::new();
    dir.write(
        "main.yml",
        "main: 1\n_test:\n  main:\n    result: 1\n    error: \"E002\"\n",
    );
    assert_exit(
        &["--test", dir.path().join("main.yml").to_str().unwrap()],
        1,
    );
}

#[test]
fn exit_code_load_error_is_two() {
    let dir = TempDir::new();
    dir.write("bad.yml", "a: 1\n---\nb: 2\n");
    // Load errors (E001/E004/E007/E015) exit with code 2 per milestone 1.23
    assert_exit(&[dir.path().join("bad.yml").to_str().unwrap()], 2);
}

#[test]
fn exit_code_extract_options_e009_is_one() {
    let dir = TempDir::new();
    dir.write("other.yml", "other: 1\n");
    assert_exit(&[dir.path().join("other.yml").to_str().unwrap()], 1);
}

#[test]
fn exit_code_extract_options_e010_is_one() {
    let dir = TempDir::new();
    dir.write("main.yml", "_ymx:\n  foo: 1\nmain: 0\n");
    assert_exit(&[dir.path().join("main.yml").to_str().unwrap()], 1);
}

#[test]
fn exit_code_compile_error_is_one() {
    // `--max-depth 1` against a self-recursive component surfaces E008 at
    // `compile`. Confirms compile-step errors map to exit 1, not 2.
    let dir = TempDir::new();
    dir.write("main.yml", "main: \"$main()\"\n");
    assert_exit(
        &[
            "--max-depth",
            "1",
            dir.path().join("main.yml").to_str().unwrap(),
        ],
        1,
    );
}

#[test]
fn exit_code_no_args_is_zero() {
    // No args shows help with exit 0
    assert_exit(&[], 0);
}

#[test]
fn exit_code_extra_positional_usage_is_two() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(
        &[
            dir.path().join("main.yml").to_str().unwrap(),
            dir.path().join("main.yml").to_str().unwrap(),
        ],
        2,
    );
}

#[test]
fn exit_code_bad_max_depth_usage_is_two() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(
        &[
            "--max-depth",
            "abc",
            dir.path().join("main.yml").to_str().unwrap(),
        ],
        2,
    );
}

#[test]
fn exit_code_bad_format_usage_is_two() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(
        &[
            "--format",
            "xml",
            dir.path().join("main.yml").to_str().unwrap(),
        ],
        2,
    );
}

#[test]
fn exit_code_unknown_flag_usage_is_two() {
    assert_exit(&["--bogus", "/tmp/main.yml"], 2);
}

#[test]
fn exit_code_missing_value_usage_is_two() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    assert_exit(&["--entry"], 2);
    assert_exit(
        &[dir.path().join("main.yml").to_str().unwrap(), "--output"],
        2,
    );
}

#[test]
fn exit_code_help_is_zero() {
    assert_exit(&["--help"], 0);
    assert_exit(&["-h"], 0);
}

// ---------------------------------------------------------------------------
// Task 6 — -c/--code integration tests. Invoke the real binary with -c flag
// and assert on stdout, stderr, and exit code.
// ---------------------------------------------------------------------------

#[test]
fn code_only_simple_scalar() {
    let out = ymx(&["-c", "main: 42"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "42");
}

#[test]
fn code_only_string() {
    let out = ymx(&["-c", "main: hello"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "\"hello\"");
}

#[test]
fn code_only_json() {
    let out = ymx(&["-c", "{\"main\": \"${1 + 1}\"}"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "2");
}

#[test]
fn inline_code_auto_format_distinguishes_explicit_tags_from_objects() {
    let tagged = ymx(&["-c", r#"{main:{"<a>":1}}"#]);
    assert_eq!(
        tagged.0.status.code(),
        Some(0),
        "inline HTML exit 0: {}",
        stderr(&tagged.0)
    );
    assert_eq!(stdout(&tagged.0), "<a>1</a>");

    let object = ymx(&["-c", r#"{main:{"a":1}}"#]);
    assert_eq!(
        object.0.status.code(),
        Some(0),
        "inline JSON exit 0: {}",
        stderr(&object.0)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&object.0.stdout).expect("inline object should emit JSON");
    assert_eq!(json, serde_json::json!({"a": 1}));
}

#[test]
fn code_only_math() {
    let out = ymx(&["-c", "main: ${10 * 5}"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "50");
}

#[test]
fn code_only_component_call() {
    let out = ymx(&["-c", "greet: \"hi\"\nmain: ${greet()}"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "\"hi\"");
}

#[test]
fn code_with_file_override() {
    let dir = TempDir::new();
    dir.write("a.yml", "comp: 1\nmain: ${comp()}");
    let out = ymx(&[dir.path().join("a.yml").to_str().unwrap(), "-c", "comp: 99"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "99");
}

#[test]
fn code_with_file_add_component() {
    let dir = TempDir::new();
    dir.write("a.yml", "x: 10");
    let out = ymx(&[
        dir.path().join("a.yml").to_str().unwrap(),
        "-c",
        "y: 20\nmain: ${y()}",
    ]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "20");
}

#[test]
fn code_with_file_math() {
    let dir = TempDir::new();
    dir.write("a.yml", "base: 5");
    let out = ymx(&[
        dir.path().join("a.yml").to_str().unwrap(),
        "-c",
        "main: ${base()}",
    ]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "5");
}

#[test]
fn code_with_file_json_override() {
    let dir = TempDir::new();
    dir.write("a.yml", "comp: 1");
    let out = ymx(&[
        dir.path().join("a.yml").to_str().unwrap(),
        "-c",
        "{\"comp\": 42, \"main\": \"${comp()}\"}",
    ]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "42");
}

#[test]
fn code_with_test_rejected() {
    let out = ymx(&["-c", "main: 1", "--test"]);
    assert_eq!(out.0.status.code(), Some(2), "exit 2 on -c+--test");
}

#[test]
fn code_no_file_terminal_stdin_outputs_result() {
    let out = ymx(&["-c", "main: 12"]);
    assert_eq!(out.0.status.code(), Some(0), "exit 0: {}", stderr(&out.0));
    assert_eq!(stdout(&out.0), "12");
}

// ---------------------------------------------------------------------------
// Lint subcommand — parsing, emit, and exit codes (milestone 1.48, task 5).
// ---------------------------------------------------------------------------

#[test]
fn lint_command_runs_without_stdin() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();
    assert_exit(&["lint", &path], 0);
}

#[test]
fn lint_command_accepts_directory_path() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().to_string_lossy().to_string();
    assert_exit(&["lint", &path], 0);
}

#[test]
fn lint_accepts_repeatable_deny_allow_fail_on_and_json_format() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let out = ymx(&[
        "lint",
        "--deny",
        "L001,L002",
        "--deny",
        "L003",
        "--allow",
        "L004,L005",
        "--fail-on",
        "none",
        "--format",
        "json",
        &path,
    ]);
    assert_eq!(out.0.status.code(), Some(0), "stderr: {}", stderr(&out.0));
    let rendered = stdout(&out.0);
    assert!(!rendered.is_empty(), "lint JSON report must not be empty");
    serde_json::from_str::<serde_json::Value>(&rendered).expect("valid lint JSON report");
}

#[test]
fn lint_rejects_unsupported_formats_with_usage_exit_code() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    for fmt in ["compact", "html", "pdf", "yml", "yaml"] {
        assert_exit(&["lint", "--format", fmt, &path], 2);
    }
}

#[test]
fn lint_rejects_compile_only_flags_with_usage_exit_code() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();

    let cases: &[&[&str]] = &[
        &["-c", "main: 1"],
        &["--code", "main: 1"],
        &["--test"],
        &["--watch", "src/"],
        &["--output", "out.json"],
        &["--pretty"],
        &["--errors"],
        &["--pdf-backend", "docker"],
    ];
    for extra in cases {
        let mut args = vec!["lint"];
        args.extend_from_slice(extra);
        args.push(&path);
        assert_exit(&args, 2);
    }
}

#[test]
fn lint_requires_exactly_one_path() {
    assert_exit(&["lint"], 2);

    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();
    assert_exit(&["lint", &path, &path], 2);
}

#[test]
fn lint_load_failure_exits_one() {
    let dir = TempDir::new();
    dir.write("bad.yml", "a: 1\n---\nb: 2\n");
    let path = dir.path().join("bad.yml").to_string_lossy().to_string();
    assert_exit(&["lint", &path], 1);
}

#[test]
fn lint_accepts_no_exec_and_no_ipc_as_no_ops() {
    let dir = TempDir::new();
    dir.write("main.yml", "main: 1\n");
    let path = dir.path().join("main.yml").to_string_lossy().to_string();
    assert_exit(&["lint", "--no-exec", "--no-ipc", &path], 0);
}

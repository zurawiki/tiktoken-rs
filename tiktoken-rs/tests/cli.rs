#![cfg(feature = "cli")]

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tiktoken"))
        .env_remove("CLICOLOR_FORCE")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A usage error or explicit input can close stdin before the parent writes.
    // Still collect the child's status and both output streams for assertions.
    if let Err(err) = child.stdin.take().unwrap().write_all(input) {
        assert_eq!(
            err.kind(),
            std::io::ErrorKind::BrokenPipe,
            "{args:?}: {err}"
        );
    }
    child.wait_with_output().unwrap()
}

fn success(args: &[&str], input: &[u8]) -> String {
    checked_output(args, input, "")
}

fn with_default(args: &[&str], input: &[u8]) -> String {
    let command = match args.first() {
        Some(&"encode") => "encode",
        Some(&"decode") => "decode",
        _ => "count",
    };
    checked_output(
        args,
        input,
        &format!(
            "tiktoken {command}: warning: assuming model gpt-6.3-astra and encoding o200k_base\n"
        ),
    )
}

fn checked_output(args: &[&str], input: &[u8], expected_stderr: &str) -> String {
    let output = run(args, input);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stderr, expected_stderr.as_bytes(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn warning_color_respects_no_color_and_leaves_stdout_plain() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tiktoken"));
    command
        .args(["count", "-t", "hello"])
        .env_remove("NO_COLOR")
        .env("CLICOLOR_FORCE", "1");
    let colored = command.output().unwrap();
    let plain = command.env("NO_COLOR", "1").output().unwrap();
    for output in [&colored, &plain] {
        assert!(output.status.success());
        assert_eq!(output.stdout, b"1\n");
    }
    assert!(
        String::from_utf8(colored.stderr)
            .unwrap()
            .contains("warning:\x1b[0m ")
    );
    assert_eq!(
        plain.stderr,
        b"tiktoken count: warning: assuming model gpt-6.3-astra and encoding o200k_base\n"
    );
}

#[test]
fn stdin_and_literal_preserve_whitespace_unicode_and_special_spellings() {
    let text = "  世界 👋\r\n<|endoftext|>\n";
    let expected = tiktoken_rs::bpe_for_model("gpt-6.3-astra")
        .unwrap()
        .encode_ordinary(text)
        .len();
    let expected = format!("{expected}\n");
    assert_eq!(with_default(&["count"], text.as_bytes()), expected);
    assert_eq!(with_default(&[], text.as_bytes()), expected);
    assert_eq!(with_default(&[], b""), "0\n");
    assert_eq!(with_default(&["count", "-"], text.as_bytes()), expected);
    assert_eq!(with_default(&["count", "-t", text], b""), expected);
    assert_eq!(with_default(&["count"], b""), "0\n");
}

#[test]
fn file_input_and_json_use_selected_model() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let bytes = std::fs::read(path).unwrap();
    let file = success(&["count", "-m", "gpt-4", "-o", "json", "--", path], b"");
    assert_eq!(
        file,
        success(&["count", "--model=gpt-4", "--output=json"], &bytes)
    );
    assert_eq!(
        file,
        success(&["--output=json", "--model=gpt-4", "--", path], b"ignored")
    );
    assert_eq!(
        with_default(&["--", path], b"ignored"),
        with_default(&["count"], &bytes)
    );
    let record: Value = serde_json::from_str(&file).unwrap();
    assert_eq!(record["model"], "gpt-4");
    assert_eq!(record["context_size"], 8192);
    let count = record["token_count"].as_u64().unwrap();
    assert!(count > 0);
    assert_eq!(record["remaining_tokens"], 8192 - count);
}

#[test]
fn estimated_model_warns_without_changing_the_json_model_id() {
    let output = checked_output(
        &["count", "-m", "gpt-6.4-mini", "-o", "json"],
        b"hello world",
        "tiktoken count: warning: estimating encoding o200k_base and context window from gpt-5.4-mini\n",
    );
    let record: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(record["model"], "gpt-6.4-mini");
    assert_eq!(record["context_size"], 400_000);
    assert_eq!(record["token_count"], 2);
    assert_eq!(run(&["count", "-m", "gpt-8"], b"").status.code(), Some(1));
}

#[test]
fn unavailable_context_is_null() {
    let output = success(
        &[
            "count",
            "-m",
            "code-search-ada-code-001",
            "-o",
            "json",
            "--text=hello",
        ],
        b"",
    );
    assert_eq!(
        serde_json::from_str::<Value>(&output).unwrap(),
        serde_json::json!({
            "model": "code-search-ada-code-001", "encoding": "r50k_base", "token_count": 1, "context_size": null,
            "remaining_tokens": null, "usage_percentage": null
        })
    );
}

#[test]
fn model_catalog_has_consistent_names_and_context() {
    let names = success(&["get", "models"], b"");
    let json = success(&["get", "models", "-o", "json"], b"");
    let rows: Vec<Value> = serde_json::from_str(&json).unwrap();
    assert!(
        names
            .lines()
            .eq(rows.iter().map(|row| row["name"].as_str().unwrap()))
    );
    assert!(
        names
            .lines()
            .all(|name| tiktoken_rs::tokenizer::get_tokenizer(name).is_some())
    );
    let table = success(&["get", "models", "-o", "wide"], b"");
    assert!(table.starts_with("MODEL\tCONTEXT\n"));
    assert!(table.contains("\ngpt-4\t8192\n"));
}

#[test]
fn usage_errors_exit_two_and_runtime_errors_exit_one() {
    for (args, input, status) in [
        (&["count", "-t", "abc", "file"][..], &[][..], 2),
        (&["count", "-o", "invalid"], &[], 2),
        (&["count", "-m", "unknown-model"], &[], 1),
        (&["count", "no-such-dir/tiktoken-missing-input"], &[], 1),
        (&["count"], &[0xff], 1),
    ] {
        let output = run(args, input);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn only_a_literal_dash_reads_stdin() {
    assert_eq!(
        success(&["count", "-m", "gpt2", "--", "-"], b"hello"),
        "1\n"
    );
    for path in ["-/", "-/."] {
        let output = run(&["count", "-m", "gpt2", "--", path], b"hello");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("cannot read")
        );
    }
}

#[test]
fn file_errors_escape_control_characters() {
    let output = run(&["count", "-m", "gpt2", "missing\nsecond line"], b"");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(error.lines().count(), 1);
    assert!(
        error.contains(r#"cannot read "missing\nsecond line""#),
        "{error}"
    );
}

#[test]
fn help_and_version_do_not_require_input() {
    assert!(success(&["count", "--help"], b"").contains("gpt-6.3-astra"));
    let help = success(&["--help"], b"");
    assert!(help.contains("tiktoken [COUNT OPTIONS] [-- FILE]"));
    assert!(help.contains("imply 'count'"));
    assert!(help.contains("tiktoken count --help"));
    assert_eq!(
        success(&["--version"], b""),
        format!("tiktoken {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn default_and_explicit_models_select_the_expected_tokenizers() {
    // This input gives different counts for o200k_base, cl100k_base and r50k_base.
    let text = "こんにちは世界 👋".as_bytes();
    let default = with_default(&["count", "-o", "json"], text);
    let record: Value = serde_json::from_str(&default).unwrap();
    assert_eq!(record["model"], "gpt-6.3-astra");
    assert_eq!(record["token_count"], 4);
    assert_eq!(record["context_size"], 1_050_000);
    assert_eq!(record["remaining_tokens"], 1_049_996);
    assert_eq!(
        default,
        success(&["count", "-m", "gpt-6.3-astra", "-o", "json"], text)
    );
    assert_eq!(success(&["count", "-m", "gpt-4.1"], text), "4\n");
    assert_eq!(success(&["count", "-m", "gpt-4"], text), "6\n");
    assert_eq!(success(&["count", "-m", "gpt2"], text), "12\n");
}

#[test]
fn leading_count_options_work_without_the_verb() {
    let input = b"Hello world\n";
    assert_eq!(success(&["-m", "gpt2"], input), "3\n");
    assert_eq!(success(&["--model=gpt2", "-"], input), "3\n");
    assert_eq!(success(&["-thello", "-mgpt2"], input), "1\n");
    assert_eq!(
        success(&["-ojson", "--model", "gpt2"], input),
        success(&["count", "-m", "gpt2", "-o", "json"], input)
    );
    assert_eq!(with_default(&["--output=plain"], input), "3\n");
    assert_eq!(run(&["-m"], b"").status.code(), Some(2));
    assert_eq!(run(&["counnt"], input).status.code(), Some(2));
}

#[test]
fn invalid_selectors_and_operands_are_usage_errors() {
    for args in [
        &["get"][..],
        &["count", "-m", "gpt-4", "-m", "gpt2"],
        &["count", "-t", "hi", "-"],
        &["count", "a", "b"],
        &["get", "models", "-o", "plain"],
    ] {
        let output = run(args, b"");
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn token_ids_round_trip_without_changing_the_input() {
    let text = "  世界 👋 e\u{301}\0\r\n<|endoftext|>\n\n";
    for (model, format) in [
        ("gpt2", "plain"),
        ("text-davinci-003", "json"),
        ("text-davinci-edit-001", "plain"),
        ("gpt-4", "json"),
        ("gpt-4o", "plain"),
        ("gpt-oss-20b", "json"),
    ] {
        let encoded = success(&["encode", "-m", model, "-o", format], text.as_bytes());
        let ids: Vec<u32> = if format == "json" {
            serde_json::from_str(&encoded).unwrap()
        } else {
            encoded
                .split_whitespace()
                .map(|id| id.parse().unwrap())
                .collect()
        };
        assert_eq!(
            ids,
            tiktoken_rs::bpe_for_model(model)
                .unwrap()
                .encode_ordinary(text)
        );
        assert_eq!(
            success(&["decode", "-m", model, "-"], encoded.as_bytes()),
            text
        );
    }
}

#[test]
fn decode_accepts_plain_or_json_and_preserves_empty_input() {
    assert_eq!(
        success(&["encode", "-m", "gpt2", "-t", "hello world"], b""),
        "31373 995\n"
    );
    assert_eq!(
        success(&["decode", "-m", "gpt2", "-t", "31373\t995"], b""),
        "hello world"
    );
    assert_eq!(
        success(&["decode", "-m", "gpt2", "-o", "json"], b" [31373,995]\n"),
        "\"hello world\"\n"
    );
    for format in ["plain", "json"] {
        let encoded = with_default(&["encode", "-o", format], b"");
        assert_eq!(with_default(&["decode"], encoded.as_bytes()), "");
    }
}

#[test]
fn invalid_ids_and_invalid_utf8_fail_without_partial_output() {
    // GPT-2 token 128 is an incomplete UTF-8 sequence.
    for input in [
        "31373 nope",
        "-1",
        "4294967296",
        "31373 999999",
        "[1.5]",
        "[1,",
        "31373 128",
    ] {
        let result = run(&["decode", "-m", "gpt2"], input.as_bytes());
        assert_eq!(result.status.code(), Some(1), "{input}");
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}

#[test]
fn pipeline_keeps_colored_warnings_separate_and_preserves_unterminated_text() {
    use std::fs::{self, File};

    // Give both processes the same stderr handle, just like a shell pipeline.
    let path = std::env::temp_dir().join(format!("tiktoken-pipeline-{}.log", std::process::id()));
    let log = File::create_new(&path).unwrap();
    let command = |name: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tiktoken"));
        cmd.arg(name)
            .env_remove("NO_COLOR")
            .env("CLICOLOR_FORCE", "1")
            .stderr(log.try_clone().unwrap())
            .stdout(Stdio::piped());
        cmd
    };
    let mut encoder = command("encode").stdin(Stdio::piped()).spawn().unwrap();
    let decoder = command("decode")
        .stdin(encoder.stdout.take().unwrap())
        .spawn()
        .unwrap();
    let text = "Hello, 世界! 🚀".as_bytes();
    encoder.stdin.take().unwrap().write_all(text).unwrap();
    let status = encoder.wait().unwrap();
    let output = decoder.wait_with_output().unwrap();
    drop(log);
    let messages = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(status.success() && output.status.success(), "{messages}");
    assert_eq!(output.stdout, text);
    let mut lines: Vec<_> = messages.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines.len(), 2, "{messages}");
    for (line, verb) in lines.iter().zip(["decode", "encode"]) {
        assert!(
            line.starts_with(&format!("tiktoken {verb}: \x1b[")),
            "{line}"
        );
        assert!(
            line.ends_with("warning:\x1b[0m assuming model gpt-6.3-astra and encoding o200k_base"),
            "{line}"
        );
    }
}

#[test]
fn decoding_text_reports_the_position_and_suggests_encode() {
    let output = run(&["decode", "-m", "gpt2"], b"15 hello");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.starts_with("error: invalid token ID at position 2\n  help:"));
    assert!(err.contains("tiktoken encode"));

    let colored = Command::new(env!("CARGO_BIN_EXE_tiktoken"))
        .args(["decode", "-m", "gpt2", "-t", "hello"])
        .env_remove("NO_COLOR")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap();
    let err = String::from_utf8(colored.stderr).unwrap();
    assert!(err.contains("\x1b[31merror:\x1b[0m"));
    assert!(err.contains("\x1b[36mhelp:\x1b[0m"));
}

#[test]
fn direct_encodings_round_trip_without_assuming_model_metadata() {
    let names = success(&["get", "encodings"], b"");
    let listed: Vec<String> =
        serde_json::from_str(&success(&["get", "encodings", "-o", "json"], b"")).unwrap();
    assert_eq!(
        listed,
        [
            "cl100k_base",
            "o200k_base",
            "o200k_harmony",
            "p50k_base",
            "p50k_edit",
            "r50k_base"
        ]
    );
    assert_eq!(names.lines().collect::<Vec<_>>(), listed);
    let text = "Hello, 世界! 🚀";
    for encoding in listed {
        let ids = success(&["encode", "-e", &encoding, "-ojson"], text.as_bytes());
        let decoded = success(&["decode", "--tokenizer", &encoding], ids.as_bytes());
        assert_eq!(decoded, text);
        let count = success(
            &[&format!("--encoding={encoding}"), "-ojson"],
            text.as_bytes(),
        );
        let ids: Vec<u32> = serde_json::from_str(&ids).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&count).unwrap(),
            serde_json::json!({
                "encoding": encoding, "model": null, "token_count": ids.len(),
                "context_size": null, "remaining_tokens": null, "usage_percentage": null
            })
        );
    }
    assert_eq!(
        success(&["-er50k_base", "-t", text], b""),
        success(&["-m", "gpt2", "-t", text], b"")
    );
}

#[test]
fn selectors_are_mutually_exclusive_in_both_orders() {
    for command in [None, Some("count"), Some("encode"), Some("decode")] {
        for flags in [
            ["-m", "gpt2", "-e", "r50k_base"],
            ["--encoding", "r50k_base", "--model", "gpt2"],
            ["--tokenizer", "r50k_base", "-m", "gpt2"],
        ] {
            let args: Vec<_> = command.into_iter().chain(flags).collect();
            let output = run(&args, b"");
            assert_eq!(output.status.code(), Some(2), "{args:?}");
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8(output.stderr)
                    .unwrap()
                    .contains("cannot be used with")
            );
        }
    }
    let output = run(&["-e", "unknown", "missing.txt"], b"");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("get encodings")
    );
}

#[test]
fn mixed_text_matches_fixed_token_ids() {
    let text = include_str!("../../perf/fixtures/mixed.txt");
    for (encoding, json) in [
        (
            "cl100k_base",
            include_str!("../../perf/fixtures/cl100k_base.json"),
        ),
        (
            "o200k_base",
            include_str!("../../perf/fixtures/o200k_base.json"),
        ),
    ] {
        let expected: Vec<u32> = serde_json::from_str(json).unwrap();
        let encoded = success(&["encode", "-e", encoding, "-o", "json"], text.as_bytes());
        assert_eq!(
            serde_json::from_str::<Vec<u32>>(&encoded).unwrap(),
            expected
        );
        assert_eq!(
            success(&["count", "-e", encoding], text.as_bytes()),
            format!("{}\n", expected.len())
        );
        assert_eq!(success(&["decode", "-e", encoding], json.as_bytes()), text);
    }
}

//! Cross the real parser with each model in one process so BPEs stay cached.

use super::{
    cli::Args,
    engine::{Engine, Tiktoken},
    normalize_args,
};
use clap::Parser;
use itertools::Itertools;
use std::ffi::OsString;

fn forms(short: &str, long: &str, value: &str) -> [Vec<OsString>; 5] {
    [
        vec![short.into(), value.into()],
        vec![format!("{short}{value}").into()],
        vec![format!("{short}={value}").into()],
        vec![long.into(), value.into()],
        vec![format!("{long}={value}").into()],
    ]
}

#[test]
fn interactive_invocation_keeps_root_help() {
    let args = normalize_args(vec!["tiktoken".into()], true);
    assert_eq!(Args::try_parse_from(args).err().unwrap().exit_code(), 2);
}

// Keep each option next to its value while varying the order of the blocks.
fn permutations(selector: (&str, &str, &str), input: &str, format: &str) -> Vec<Vec<OsString>> {
    let mut cases = Vec::new();
    let mut sources = forms("-t", "--text", input).to_vec();
    sources.push(vec!["-".into()]);
    sources.push(vec![]);
    let mut outputs = forms("-o", "--output", format).to_vec();
    if format == "plain" {
        outputs.push(vec![]);
    }
    for selector in forms(selector.0, selector.1, selector.2) {
        let selector = selector.as_slice();
        for output in &outputs {
            for source in &sources {
                let blocks = [selector, output.as_slice(), source.as_slice()]
                    .into_iter()
                    .filter(|block| !block.is_empty())
                    .collect_vec();
                let n = blocks.len();
                for order in blocks.into_iter().permutations(n) {
                    let flags = order.concat();
                    if source.is_empty() {
                        // Stdin after -- must stay at the end.
                        cases.push([flags.clone(), vec!["--".into()]].concat());
                        cases.push([flags.clone(), vec!["--".into(), "-".into()]].concat());
                    }
                    cases.push(flags);
                }
            }
        }
    }
    cases
}

#[test]
#[ignore = "exhaustive CLI matrix runs in release mode in CI"]
fn all_models() {
    // The ASCII digit 0 is token 15 in every bundled vocabulary.
    let mut checked = 0;
    let models = Tiktoken.models().map(|name| ("-m", "--model", name));
    let encodings = Tiktoken.encodings().map(|name| ("-e", "--encoding", name));
    for selector in models.chain(encodings) {
        let (model, encoding) = if selector.0 == "-m" {
            (
                Some(selector.2),
                Tiktoken.encoding_for_model(selector.2).unwrap(),
            )
        } else {
            (None, selector.2)
        };
        for (verb, input, plain, json) in [
            ("count", "0", "1\n", ""),
            ("", "0", "1\n", ""),
            ("encode", "0", "15\n", "[15]\n"),
            ("decode", "15", "0", "\"0\"\n"),
            ("decode", "[15]", "0", "\"0\"\n"),
        ] {
            for (format, expected) in [("plain", plain), ("json", json)] {
                for flags in permutations(selector, input, format) {
                    let mut argv = vec![OsString::from("tiktoken")];
                    if !verb.is_empty() {
                        argv.push(verb.into());
                    }
                    argv.extend(flags);
                    let args = Args::try_parse_from(normalize_args(argv, false)).unwrap();
                    let result = args.run(&Tiktoken, input.as_bytes()).unwrap();
                    if matches!(verb, "" | "count") && format == "json" {
                        let row: serde_json::Value = serde_json::from_str(&result).unwrap();
                        assert_eq!(row["model"].as_str(), model);
                        assert_eq!(row["encoding"], encoding);
                        assert_eq!(row["token_count"], 1);
                    } else {
                        assert_eq!(result, expected, "{selector:?} {verb}");
                    }
                    checked += 1;
                }
            }
        }
    }
    println!("Checked {checked} CLI invocations");
}

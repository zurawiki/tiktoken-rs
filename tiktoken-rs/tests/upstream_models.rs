//! Check the pinned upstream tables without importing Python or fetching any data.

use std::path::Path;

use tiktoken_rs::tokenizer::{Tokenizer::*, get_tokenizer, model_names};

#[test]
fn upstream_model_mappings_are_preserved() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // The published crate contains the tests, but not the repository submodule.
    if !root.join(".gitmodules").exists() {
        return;
    }
    let path = root.join("vendor/tiktoken/tiktoken/model.py");
    if !path.exists() && std::env::var_os("GITHUB_ACTIONS").is_none() {
        eprintln!("Skipping upstream comparison. Run git submodule update --init first.");
        return;
    }
    let source = std::fs::read_to_string(path).expect("initialize the vendor/tiktoken submodule");
    for (table, prefix) in [
        ("MODEL_TO_ENCODING", false),
        ("MODEL_PREFIX_TO_ENCODING", true),
    ] {
        let rows = source
            .split_once(table)
            .unwrap()
            .1
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        let mut checked = 0;
        for row in rows.lines() {
            let row = row.split('#').next().unwrap().trim().trim_end_matches(',');
            if row.is_empty() {
                continue;
            }
            let (key, value) = row
                .split_once("\": \"")
                .unwrap_or_else(|| panic!("unexpected upstream row {row}"));
            let key = key.trim_start_matches('"');
            let expected = match value.trim_end_matches('"') {
                "o200k_base" => O200kBase,
                "o200k_harmony" => O200kHarmony,
                "cl100k_base" => Cl100kBase,
                "p50k_base" => P50kBase,
                "p50k_edit" => P50kEdit,
                "r50k_base" => R50kBase,
                "gpt2" => Gpt2,
                other => panic!("unrecognized upstream tokenizer {other} for {key}"),
            };
            let model = if !prefix {
                assert!(model_names().any(|name| name == key), "missing {key}");
                key.to_owned()
            } else if key.starts_with("ft:") {
                format!("{key}:org:id")
            } else {
                format!("{key}snapshot")
            };
            assert_eq!(get_tokenizer(&model), Some(expected), "{model}");
            checked += 1;
        }
        assert!(checked > 0, "empty upstream table {table}");
    }
}

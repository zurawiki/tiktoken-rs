use tiktoken_rs::model::get_context_size;

#[test]
fn test_finetuned_context_size() {
    assert_eq!(
        get_context_size("ft:gpt-3.5-turbo-0125:custom"),
        get_context_size("gpt-3.5-turbo-0125")
    );
    assert_eq!(
        get_context_size("ft:gpt-4o:custom"),
        get_context_size("gpt-4o")
    );
    assert_eq!(get_context_size("ft:gpt-5.4:org:name:id"), Some(1_050_000));
    assert_eq!(get_context_size("ft:gpt-5.4-mini:org"), Some(400_000));
}

#[test]
fn test_o_series_context_size() {
    assert_eq!(get_context_size("o1"), Some(200_000));
    assert_eq!(get_context_size("o1-pro"), Some(200_000));
    assert_eq!(get_context_size("o1-mini"), Some(128_000));
    assert_eq!(get_context_size("o1-preview"), Some(128_000));
    assert_eq!(get_context_size("o3"), Some(200_000));
    assert_eq!(get_context_size("o3-mini"), Some(200_000));
    assert_eq!(get_context_size("o3-pro"), Some(200_000));
    assert_eq!(get_context_size("o4-mini"), Some(200_000));
}

#[test]
fn test_gpt6_context_size() {
    for model in [
        "gpt-6",
        "gpt-6-astra",
        "gpt-6-sol",
        "gpt-6-luna",
        "gpt-6-future",
        "gpt-6.1",
        "gpt-6-astra-2026-09-03",
    ] {
        assert_eq!(get_context_size(model), Some(1_050_000), "{model}");
    }
    assert_eq!(get_context_size("gpt-60"), None);
}

#[test]
fn gpt6_tokenizer_is_available_for_releases_and_snapshots() {
    use tiktoken_rs::tokenizer::{Tokenizer, get_tokenizer, model_names};

    for id in [
        "gpt-6.3-astra",
        "gpt-6.2-sol",
        "gpt-6.1-terra",
        "gpt-6-luna",
    ] {
        assert!(model_names().any(|name| name == id), "{id}");
    }
    for id in [
        "gpt-6",
        "gpt-6-astra-2026-09-03",
        "ft:gpt-6-luna:org:id",
        "gpt-6.1",
    ] {
        assert_eq!(get_tokenizer(id), Some(Tokenizer::O200kBase), "{id}");
    }
    for id in ["gpt-60", "gpt-6_future", "gpt-70"] {
        assert_eq!(get_tokenizer(id), None, "{id}");
    }
}

#[test]
fn test_gpt5_context_size() {
    assert_eq!(get_context_size("gpt-5"), Some(400_000));
    assert_eq!(get_context_size("gpt-5-mini"), Some(400_000));
    assert_eq!(get_context_size("gpt-5-nano"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.4"), Some(1_050_000));
    assert_eq!(get_context_size("gpt-5.4-pro"), Some(1_050_000));
    assert_eq!(get_context_size("gpt-5.4-mini"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.4-nano"), Some(400_000));
    // gpt-5.2 / 5.3 / codex variants
    assert_eq!(get_context_size("gpt-5.2"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.2-pro"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.2-codex"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.3-codex"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.3-codex-spark"), Some(128_000));
    assert_eq!(get_context_size("gpt-5.1-codex"), Some(400_000));
    assert_eq!(get_context_size("gpt-5.1-codex-mini"), Some(400_000));
    assert_eq!(get_context_size("gpt-5-codex"), Some(400_000));
    assert_eq!(get_context_size("codex-mini-latest"), Some(200_000));
}

#[test]
fn test_gpt4_context_size() {
    assert_eq!(get_context_size("gpt-4"), Some(8192));
    assert_eq!(get_context_size("gpt-4-turbo"), Some(128_000));
    assert_eq!(get_context_size("gpt-4-turbo-preview"), Some(128_000));
    assert_eq!(get_context_size("gpt-4-turbo-2024-04-09"), Some(128_000));
    assert_eq!(
        get_context_size("ft:gpt-4-turbo:org:name:id"),
        Some(128_000)
    );
    assert_eq!(get_context_size("gpt-4.5-preview"), Some(128_000));
    assert_eq!(get_context_size("gpt-4.1"), Some(1_047_576));
    assert_eq!(get_context_size("gpt-4.1-mini"), Some(1_047_576));
    assert_eq!(get_context_size("gpt-4.1-nano"), Some(1_047_576));
    assert_eq!(get_context_size("chatgpt-4o-latest"), Some(128_000));
    assert_eq!(get_context_size("gpt-4o"), Some(128_000));
    assert_eq!(get_context_size("gpt-4o-mini"), Some(128_000));
}

#[test]
fn test_gpt35_aliases() {
    // Common shorthand and Azure deployment name should resolve like gpt-3.5-turbo
    assert_eq!(get_context_size("gpt-3.5"), Some(16_385));
    assert_eq!(get_context_size("gpt-35-turbo"), Some(16_385));
}

#[test]
fn test_unknown_model_returns_none() {
    assert_eq!(get_context_size("foo"), None);
    assert_eq!(get_context_size("not-a-model"), None);
    assert_eq!(get_context_size(""), None);
}

#[test]
fn legacy_model_variants_take_precedence_over_family_defaults() {
    for (model, expected) in [
        ("gpt-3.5-turbo-instruct", 4096),
        ("gpt-3.5-turbo-instruct-0914", 4096),
        ("gpt-35-turbo-instruct", 4096),
        ("gpt-3.5-turbo", 16_385),
        ("davinci-002", 16_384),
        ("ft:babbage-002:custom", 16_384),
        ("babbage-002", 16_384),
        ("davinci", 2049),
        ("babbage", 2049),
    ] {
        assert_eq!(get_context_size(model), Some(expected), "{model}");
    }
}

#[test]
fn gpt5_release_windows_do_not_change_sibling_models() {
    for name in [
        "gpt-5.5",
        "gpt-5.5-2026-04-23",
        "gpt-5.5-pro-2026-04-23",
        "gpt-5.6-sol",
        "gpt-5.6-luna",
        "gpt-5.6-terra",
        "ft:gpt-5.6-sol:org:id",
    ] {
        assert_eq!(get_context_size(name), Some(1_050_000), "{name}");
    }
    for name in ["gpt-5.4-mini-2026-03-17", "gpt-5.4-nano", "gpt-5.5-unknown"] {
        assert_eq!(get_context_size(name), Some(400_000), "{name}");
    }
}

#[test]
fn reference_windows_override_broad_family_defaults() {
    for (model, expected) in [
        ("gpt-5-chat-latest", 128_000),
        ("gpt-5.1-chat-latest", 128_000),
        ("ft:gpt-5.2-chat-latest:org:id", 128_000),
        ("gpt-5.3-chat-latest", 128_000),
        ("gpt-5.2-2025-12-11", 400_000),
        ("gpt-5.6-cyber", 400_000),
        ("gpt-6.2-cyber", 1_050_000),
        ("gpt-4o-realtime-preview-2024-12-17", 32_000),
        ("gpt-4o-mini-realtime-preview", 16_000),
        ("gpt-4o-transcribe-diarize", 16_000),
        ("gpt-4o-mini-tts", 2_000),
        ("gpt-4o-mini-search-preview-2025-03-11", 128_000),
        ("gpt-4-vision-preview", 128_000),
        ("gpt-3.5-turbo-0301", 4096),
        ("gpt-3.5-turbo-0613", 4096),
        ("gpt-3.5-turbo-16k-0613", 16_385),
        ("text-embedding-3-large", 8192),
        ("text-embedding-3-small", 8192),
        ("gpt2", 1024),
        ("gpt-2", 1024),
    ] {
        assert_eq!(get_context_size(model), Some(expected), "{model}");
        assert!(
            tiktoken_rs::tokenizer::get_tokenizer(model).is_some(),
            "{model}"
        );
    }
}

#[test]
fn unlisted_gpt_versions_inherit_the_latest_matching_variant() {
    use tiktoken_rs::model::estimated_from;
    use tiktoken_rs::tokenizer::{Tokenizer, get_tokenizer, model_names};

    // Hypothetical releases, deliberately absent from the public catalog.
    for (id, source, window) in [
        ("gpt-5.7", "gpt-5.5", 1_050_000),
        ("gpt-5.10-cyber", "gpt-5.6-cyber", 400_000),
        ("gpt-6.4-astra", "gpt-6.3-astra", 1_050_000),
        ("gpt-6.4-mini", "gpt-5.4-mini", 400_000),
        ("gpt-6.4-nano-2027-01-01", "gpt-5.4-nano", 400_000),
        ("gpt-6.4-codex-spark", "gpt-5.3-codex-spark", 128_000),
        (
            "ft:gpt-6.4-chat-latest:org:id",
            "gpt-5.3-chat-latest",
            128_000,
        ),
        ("gpt-7", "gpt-6", 1_050_000),
        ("gpt-7.1-sol", "gpt-6.2-sol", 1_050_000),
    ] {
        assert_eq!(estimated_from(id), Some(source), "{id}");
        assert_eq!(get_tokenizer(id), Some(Tokenizer::O200kBase), "{id}");
        assert_eq!(get_context_size(id), Some(window), "{id}");
        assert!(!model_names().any(|name| name == id));
    }
}

#[test]
fn registered_entries_and_unrelated_names_are_never_extrapolated() {
    use tiktoken_rs::model::estimated_from;
    use tiktoken_rs::tokenizer::{get_tokenizer, model_names};
    assert_eq!(
        get_tokenizer("gpt-35-turbo"),
        Some(tiktoken_rs::tokenizer::Tokenizer::Cl100kBase)
    );
    for id in model_names().chain([
        "gpt-5.5-pro-2026-04-23",
        "ft:gpt-6.3-astra:org:id",
        "gpt-5.5-unknown",
        "gpt-oss-20b",
    ]) {
        assert_eq!(estimated_from(id), None, "{id}");
    }
    for id in [
        "gpt-7-unknown",
        "gpt-7-",
        "gpt-7.beta",
        "gpt-7.1.2",
        "gpt-07",
        "gpt-70",
        "gpt-8",
        "other-7-mini",
    ] {
        assert_eq!(estimated_from(id), None, "{id}");
        assert_eq!(get_context_size(id), None, "{id}");
        assert_eq!(get_tokenizer(id), None, "{id}");
    }
}

#[test]
fn open_weight_models_are_listed_with_their_own_context_windows() {
    use tiktoken_rs::tokenizer::{Tokenizer, get_tokenizer, model_names};

    // Fixtures from the publisher tokenizers using Hugging Face tokenizers 0.21.4.
    for name in [
        "gpt-oss-20b",
        "gpt-oss-120b",
        "gpt-oss-safeguard-20b",
        "gpt-oss-safeguard-120b",
    ] {
        for id in [name, &format!("openai/{name}")] {
            assert!(model_names().any(|n| n == id), "{id}");
            assert_eq!(get_tokenizer(id), Some(Tokenizer::O200kHarmony), "{id}");
            assert_eq!(get_context_size(id), Some(131_072), "{id}");
            assert_eq!(
                tiktoken_rs::bpe_for_model(id)
                    .unwrap()
                    .encode_with_special_tokens("<|start|>hello<|end|>"),
                [200006, 24912, 200007],
                "{id}"
            );
        }
    }

    for (prefix, count, window) in [
        ("openai-community/gpt2", 4, 1024),
        ("distilbert/distilgpt2", 1, 1024),
        ("microsoft/DialoGPT-", 3, 1024),
        ("sshleifer/tiny-gpt2", 1, 1024),
        ("EleutherAI/gpt-neo-", 3, 2048),
        ("cerebras-archive/Cerebras-GPT-", 7, 2048),
        ("roneneldan/TinyStories-", 14, 2048),
    ] {
        let ids = model_names().filter(|name| name.starts_with(prefix));
        let mut seen = 0;
        for id in ids {
            seen += 1;
            assert_eq!(get_tokenizer(id), Some(Tokenizer::Gpt2), "{id}");
            assert_eq!(get_context_size(id), Some(window), "{id}");
            let bpe = tiktoken_rs::bpe_for_model(id).unwrap();
            assert_eq!(
                bpe.encode_with_special_tokens("Hello, 世界!\n<|endoftext|>"),
                [15496, 11, 220, 10310, 244, 45911, 234, 0, 198, 50256],
                "{id}"
            );
        }
        assert_eq!(seen, count, "{prefix}");
    }
    assert_eq!(
        get_context_size("roneneldan/TinyStories-Instuct-1Layer-21M"),
        Some(2048)
    );
    for id in [
        "EleutherAI/gpt-neox-20b",
        "EleutherAI/gpt-neo-125m-extra",
        "openai/gpt-oss-unknown",
        "microsoft/DialoGPT-XL",
        "roneneldan/TinyStories-99M",
    ] {
        assert_eq!(get_tokenizer(id), None, "{id}");
        assert_eq!(get_context_size(id), None, "{id}");
    }
}

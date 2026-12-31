/*!
 * lists out the available tokenizers for different OpenAI models.
 */

use std::{collections::HashMap, sync::LazyLock};

/// Enum representing the available tokenizers for different OpenAI models.
///
/// This enum lists the possible tokenizer types that can be used for tokenizing text
/// when working with various OpenAI models.
///
/// # Example
///
/// ```
/// use tiktoken_rs::tokenizer::Tokenizer;
///
/// let tokenizer = Tokenizer::Cl100kBase;
/// ```
#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
pub enum Tokenizer {
    O200kHarmony,
    O200kBase,
    Cl100kBase,
    P50kBase,
    R50kBase,
    P50kEdit,
    Gpt2,
}

// Keep this in sync with:
// https://github.com/openai/tiktoken/blob/0.14.0/tiktoken/model.py#L7-L27
const MODEL_PREFIX_TO_TOKENIZER: &[(&str, Tokenizer)] = &[
    ("o1-", Tokenizer::O200kBase),
    ("o3-", Tokenizer::O200kBase),
    ("o4-mini-", Tokenizer::O200kBase),
    // chat
    ("gpt-5", Tokenizer::O200kBase),
    ("gpt-4.5-", Tokenizer::O200kBase),
    ("gpt-4.1-", Tokenizer::O200kBase),
    ("chatgpt-4o-", Tokenizer::O200kBase),
    ("gpt-4o-", Tokenizer::O200kBase), // e.g., gpt-4o-2024-05-13
    ("gpt-4-", Tokenizer::Cl100kBase), // e.g., gpt-4-0314, etc., plus gpt-4-32k
    ("gpt-3.5-turbo-", Tokenizer::Cl100kBase), // e.g, gpt-3.5-turbo-0301, -0401, etc.
    ("gpt-35-turbo-", Tokenizer::Cl100kBase), // Azure deployment name
    ("gpt-oss-", Tokenizer::O200kHarmony),
];

// OpenAI groups GPT-6.x with GPT-5.x at https://developers.openai.com/api/docs/tokenizer.
// Keep these extensions separate until upstream tiktoken includes GPT-6.
const EXTRA_MODEL_PREFIX_TO_TOKENIZER: &[(&str, Tokenizer)] = &[
    ("codex-mini", Tokenizer::O200kBase),
    ("gpt-6-", Tokenizer::O200kBase),
    ("gpt-6.", Tokenizer::O200kBase),
];

// Keep this in sync with:
// https://github.com/openai/tiktoken/blob/0.14.0/tiktoken/model.py#L29-L85
const MODEL_TO_TOKENIZER: &[(&str, Tokenizer)] = &[
    // reasoning
    ("o1", Tokenizer::O200kBase),
    ("o3", Tokenizer::O200kBase),
    ("o4-mini", Tokenizer::O200kBase),
    // chat
    ("gpt-5", Tokenizer::O200kBase),
    ("gpt-4.1", Tokenizer::O200kBase),
    ("gpt-4o", Tokenizer::O200kBase),
    ("gpt-4", Tokenizer::Cl100kBase),
    ("gpt-3.5-turbo", Tokenizer::Cl100kBase),
    ("gpt-3.5", Tokenizer::Cl100kBase),      // Common shorthand
    ("gpt-35-turbo", Tokenizer::Cl100kBase), // Azure deployment name
    // base
    ("davinci-002", Tokenizer::Cl100kBase),
    ("babbage-002", Tokenizer::Cl100kBase),
    // embeddings
    ("text-embedding-ada-002", Tokenizer::Cl100kBase),
    ("text-embedding-3-small", Tokenizer::Cl100kBase),
    ("text-embedding-3-large", Tokenizer::Cl100kBase),
    // DEPRECATED MODELS
    // text (DEPRECATED)
    ("text-davinci-003", Tokenizer::P50kBase),
    ("text-davinci-002", Tokenizer::P50kBase),
    ("text-davinci-001", Tokenizer::R50kBase),
    ("text-curie-001", Tokenizer::R50kBase),
    ("text-babbage-001", Tokenizer::R50kBase),
    ("text-ada-001", Tokenizer::R50kBase),
    ("davinci", Tokenizer::R50kBase),
    ("curie", Tokenizer::R50kBase),
    ("babbage", Tokenizer::R50kBase),
    ("ada", Tokenizer::R50kBase),
    // code (DEPRECATED)
    ("code-davinci-002", Tokenizer::P50kBase),
    ("code-davinci-001", Tokenizer::P50kBase),
    ("code-cushman-002", Tokenizer::P50kBase),
    ("code-cushman-001", Tokenizer::P50kBase),
    ("davinci-codex", Tokenizer::P50kBase),
    ("cushman-codex", Tokenizer::P50kBase),
    // edit (DEPRECATED)
    ("text-davinci-edit-001", Tokenizer::P50kEdit),
    ("code-davinci-edit-001", Tokenizer::P50kEdit),
    // old embeddings (DEPRECATED)
    ("text-similarity-davinci-001", Tokenizer::R50kBase),
    ("text-similarity-curie-001", Tokenizer::R50kBase),
    ("text-similarity-babbage-001", Tokenizer::R50kBase),
    ("text-similarity-ada-001", Tokenizer::R50kBase),
    ("text-search-davinci-doc-001", Tokenizer::R50kBase),
    ("text-search-curie-doc-001", Tokenizer::R50kBase),
    ("text-search-babbage-doc-001", Tokenizer::R50kBase),
    ("text-search-ada-doc-001", Tokenizer::R50kBase),
    ("code-search-babbage-code-001", Tokenizer::R50kBase),
    ("code-search-ada-code-001", Tokenizer::R50kBase),
    // GPT-6 names from https://developers.openai.com/api/docs/models
    ("gpt-6", Tokenizer::O200kBase),
    ("gpt-6-luna", Tokenizer::O200kBase),
    ("gpt-6.1-terra", Tokenizer::O200kBase),
    ("gpt-6.2-sol", Tokenizer::O200kBase),
    ("gpt-6.3-astra", Tokenizer::O200kBase),
    // open source
    ("gpt2", Tokenizer::Gpt2),
    ("gpt-2", Tokenizer::Gpt2), // Maintains consistency with gpt-4
];

static MODEL_TO_TOKENIZER_MAP: LazyLock<HashMap<&'static str, Tokenizer>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    MODEL_TO_TOKENIZER.iter().for_each(|&(model, tokenizer)| {
        map.insert(model, tokenizer);
    });
    map
});

/// Iterate over registered model names and aliases without initializing any tokenizer.
/// Models recognized only by prefix (such as dated snapshots) are omitted.
pub fn model_names() -> impl Iterator<Item = &'static str> {
    MODEL_TO_TOKENIZER.iter().map(|&(name, _)| name)
}

/// Returns the tokenizer type used by a model.
///
/// This function retrieves the corresponding tokenizer enum variant for the given model name. It first looks
/// for an exact match in the `MODEL_TO_TOKENIZER` mapping. If it doesn't find a match, it checks for
/// model name prefixes in the `MODEL_PREFIX_TO_TOKENIZER` mapping.
///
/// # Arguments
///
/// * `model_name` - A string slice representing the model name for which the tokenizer should be retrieved.
///
/// # Examples
///
/// ```
/// use tiktoken_rs::tokenizer::{get_tokenizer, Tokenizer};
/// let model = "gpt-4-0314";
/// let tokenizer = get_tokenizer(model).unwrap();
/// assert_eq!(tokenizer, Tokenizer::Cl100kBase);
/// ```
///
/// # Returns
///
/// If a tokenizer is found for the given model name, the function returns an `Option` containing the tokenizer
/// enum variant; otherwise, it returns `None`.
pub fn get_tokenizer(model_name: &str) -> Option<Tokenizer> {
    if let Some(rest) = model_name.strip_prefix("ft:") {
        let base = rest.split(':').next().unwrap_or(rest);
        return get_tokenizer(base);
    }
    if let Some(tokenizer) = MODEL_TO_TOKENIZER_MAP.get(model_name) {
        return Some(*tokenizer);
    }
    if let Some(tokenizer) = MODEL_PREFIX_TO_TOKENIZER
        .iter()
        .find(|(model_prefix, _)| model_name.starts_with(*model_prefix))
    {
        return Some(tokenizer.1);
    }
    if let Some(tokenizer) = EXTRA_MODEL_PREFIX_TO_TOKENIZER
        .iter()
        .find(|(model_prefix, _)| model_name.starts_with(*model_prefix))
    {
        return Some(tokenizer.1);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpt6_uses_the_same_encoding_as_gpt5() {
        for name in [
            "gpt-6",
            "gpt-6-luna",
            "gpt-6.1-terra",
            "gpt-6.2-sol",
            "gpt-6.3-astra",
            "gpt-6-astra-2026-09-03",
            "ft:gpt-6-luna:org:custom",
        ] {
            assert_eq!(get_tokenizer(name), Some(Tokenizer::O200kBase), "{name}");
        }
        for name in ["gpt-60", "gpt-6_future", "gpt-7"] {
            assert_eq!(get_tokenizer(name), None, "{name}");
        }
    }

    #[test]
    fn test_gpt5_prefix_matches_upstream() {
        // Upstream accepts any name beginning with "gpt-5", including unknown suffixes.
        for suffix in ["", "-mini", ".4", "_future"] {
            assert_eq!(
                get_tokenizer(&format!("gpt-5{suffix}")),
                Some(Tokenizer::O200kBase)
            );
        }
    }

    #[test]
    fn test_get_tokenizer() {
        // GPT-5 series
        assert_eq!(get_tokenizer("gpt-5"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5-mini"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5-nano"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.4"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.4-mini"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.4-pro"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.2"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.2-pro"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.2-codex"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("gpt-5.1-codex"), Some(Tokenizer::O200kBase));
        assert_eq!(
            get_tokenizer("gpt-5.1-codex-mini"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(get_tokenizer("gpt-5.3-codex"), Some(Tokenizer::O200kBase));
        assert_eq!(
            get_tokenizer("gpt-5.3-codex-spark"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(get_tokenizer("gpt-5-codex"), Some(Tokenizer::O200kBase));
        assert_eq!(get_tokenizer("codex-mini"), Some(Tokenizer::O200kBase));
        assert_eq!(
            get_tokenizer("codex-mini-latest"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(get_tokenizer("gpt-5.0"), Some(Tokenizer::O200kBase));
        // Reasoning series
        assert_eq!(get_tokenizer("o4-mini"), Some(Tokenizer::O200kBase));
        assert_eq!(
            get_tokenizer("o4-mini-2026-06-02"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(get_tokenizer("o4"), None);
        assert_eq!(get_tokenizer("o4-pro"), None);
        // GPT-4 series
        assert_eq!(get_tokenizer("gpt-4o"), Some(Tokenizer::O200kBase));
        assert_eq!(
            get_tokenizer("gpt-4o-2024-05-13"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(
            get_tokenizer("chatgpt-4o-latest"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(
            get_tokenizer("gpt-4-0125-preview"),
            Some(Tokenizer::Cl100kBase)
        );
        assert_eq!(get_tokenizer("gpt-4-32k-0314"), Some(Tokenizer::Cl100kBase));
        assert_eq!(
            get_tokenizer("gpt-4-1106-preview"),
            Some(Tokenizer::Cl100kBase)
        );
        // GPT-3.5 series
        assert_eq!(
            get_tokenizer("gpt-3.5-turbo-0125"),
            Some(Tokenizer::Cl100kBase),
        );
        assert_eq!(
            get_tokenizer("gpt-3.5-turbo-1106"),
            Some(Tokenizer::Cl100kBase),
        );
        assert_eq!(get_tokenizer("gpt-3.5-turbo"), Some(Tokenizer::Cl100kBase));
        assert_eq!(
            get_tokenizer("gpt-3.5-turbo-0301"),
            Some(Tokenizer::Cl100kBase)
        );
        // gpt-oss
        assert_eq!(get_tokenizer("gpt-oss-20b"), Some(Tokenizer::O200kHarmony));
        assert_eq!(get_tokenizer("gpt-oss-120b"), Some(Tokenizer::O200kHarmony));
        // Fine-tuned (ft: prefix stripped, then resolved via base model)
        assert_eq!(
            get_tokenizer("ft:gpt-3.5-turbo:XXXXXX:2023-11-11"),
            Some(Tokenizer::Cl100kBase)
        );
        assert_eq!(
            get_tokenizer("ft:gpt-4o:org:name:id"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(
            get_tokenizer("ft:gpt-5:org:name"),
            Some(Tokenizer::O200kBase)
        );
        assert_eq!(
            get_tokenizer("ft:davinci-002:org"),
            Some(Tokenizer::Cl100kBase)
        );
        // Deprecated / legacy
        assert_eq!(get_tokenizer("text-davinci-003"), Some(Tokenizer::P50kBase));
        assert_eq!(
            get_tokenizer("code-search-ada-code-001"),
            Some(Tokenizer::R50kBase)
        );
        // Unknown
        assert_eq!(get_tokenizer("foo"), None);
    }
}

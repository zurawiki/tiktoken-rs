/*!
 * lists out the available tokenizers for different OpenAI models.
 */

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

/// Iterate over registered model names and aliases without initializing a tokenizer.
/// Prefix-only matches are omitted.
pub fn model_names() -> impl Iterator<Item = &'static str> {
    crate::catalog::names()
}

/// Returns the tokenizer type used by a model.
///
/// Registered names take precedence over [version estimates](crate::model::estimated_from)
/// and family prefixes. An inferred tokenizer may differ from the released model.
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
    crate::catalog::tokenizer(model_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpt5_prefix_matches_upstream() {
        // Upstream accepts any name beginning with "gpt-5", including unknown suffixes.
        for suffix in ["", "-mini", ".4", "_future"] {
            assert_eq!(
                get_tokenizer(&format!("gpt-5{suffix}")),
                Some(Tokenizer::O200kBase)
            );
        }
        assert_eq!(get_tokenizer("gpt-6_future"), None);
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

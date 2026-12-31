//! Model data only. See CONTRIBUTING.md for the update checklist.

use super::{Model, exact, release};
use crate::tokenizer::Tokenizer::{self, *};

// Named releases and aliases, including those from vendor/tiktoken/tiktoken/model.py.
// A missing context uses the context rules below, independently of the tokenizer.
pub(super) const MODELS: &[Model] = &[
    // https://developers.openai.com/api/docs/models and /api/docs/tokenizer
    // Local additions until upstream tiktoken lists GPT-6.
    release("gpt-6.3-astra", O200kBase, 1_050_000),
    release("gpt-6.2-astra", O200kBase, 1_050_000),
    release("gpt-6.2-cyber", O200kBase, 1_050_000),
    release("gpt-6.2-sol", O200kBase, 1_050_000),
    release("gpt-6.1-sol", O200kBase, 1_050_000),
    release("gpt-6.1-terra", O200kBase, 1_050_000),
    release("gpt-6-astra", O200kBase, 1_050_000),
    release("gpt-6-cyber", O200kBase, 1_050_000),
    release("gpt-6-sol", O200kBase, 1_050_000),
    release("gpt-6-luna", O200kBase, 1_050_000),
    exact("gpt-6", O200kBase, Some(1_050_000)),
    // reasoning
    exact("o1", O200kBase, None),
    release("o1-mini", O200kBase, 128_000),
    release("o1-preview", O200kBase, 128_000),
    release("o1-pro", O200kBase, 200_000),
    release("o3-mini", O200kBase, 200_000),
    release("o3-pro", O200kBase, 200_000),
    release("o3-deep-research", O200kBase, 200_000),
    release("o4-mini-deep-research", O200kBase, 200_000),
    exact("gpt-oss-20b", O200kHarmony, Some(131_072)),
    exact("gpt-oss-120b", O200kHarmony, Some(131_072)),
    // Same tokenizer as GPT-OSS. See docs/model-sources.md for the pinned files.
    exact("gpt-oss-safeguard-20b", O200kHarmony, Some(131_072)),
    exact("gpt-oss-safeguard-120b", O200kHarmony, Some(131_072)),
    exact("o3", O200kBase, None),
    exact("o4-mini", O200kBase, None),
    // chat
    // Context windows from https://developers.openai.com/api/docs/models/<model-id>
    release("gpt-5.6-cyber", O200kBase, 400_000),
    release("gpt-5.6-sol", O200kBase, 1_050_000),
    release("gpt-5.6-luna", O200kBase, 1_050_000),
    release("gpt-5.6-terra", O200kBase, 1_050_000),
    release("gpt-5.5", O200kBase, 1_050_000),
    release("gpt-5.5-pro", O200kBase, 1_050_000),
    release("gpt-5.4", O200kBase, 1_050_000),
    release("gpt-5.4-pro", O200kBase, 1_050_000),
    release("gpt-5.4-mini", O200kBase, 400_000),
    release("gpt-5.4-nano", O200kBase, 400_000),
    // Chat aliases have smaller windows than their base models.
    exact("gpt-5.3-chat-latest", O200kBase, Some(128_000)),
    exact("gpt-5.2-chat-latest", O200kBase, Some(128_000)),
    exact("gpt-5.1-chat-latest", O200kBase, Some(128_000)),
    exact("gpt-5-chat-latest", O200kBase, Some(128_000)),
    release("gpt-5.2", O200kBase, 400_000),
    release("gpt-5.2-pro", O200kBase, 400_000),
    release("gpt-5.1", O200kBase, 400_000),
    release("gpt-5-pro", O200kBase, 400_000),
    release("gpt-5-mini", O200kBase, 400_000),
    release("gpt-5-nano", O200kBase, 400_000),
    exact("gpt-5", O200kBase, None),
    // https://openai.com/index/introducing-gpt-5-3-codex-spark/
    release("gpt-5.3-codex-spark", O200kBase, 128_000),
    release("gpt-5.3-codex", O200kBase, 400_000),
    release("gpt-5.2-codex", O200kBase, 400_000),
    release("gpt-5.1-codex", O200kBase, 400_000),
    release("gpt-5.1-codex-mini", O200kBase, 400_000),
    release("gpt-5.1-codex-max", O200kBase, 400_000),
    release("gpt-5-codex", O200kBase, 400_000),
    exact("codex-mini-latest", O200kBase, Some(200_000)),
    // GPT-4 and previews. These windows apply to text token accounting only.
    release("gpt-4.5-preview", O200kBase, 128_000),
    release("gpt-4.1-mini", O200kBase, 1_047_576),
    release("gpt-4.1-nano", O200kBase, 1_047_576),
    release("gpt-4o-mini", O200kBase, 128_000),
    exact("chatgpt-4o-latest", O200kBase, Some(128_000)),
    release("gpt-4o-search-preview", O200kBase, 128_000),
    release("gpt-4o-mini-search-preview", O200kBase, 128_000),
    release("gpt-4o-realtime-preview", O200kBase, 32_000),
    release("gpt-4o-mini-realtime-preview", O200kBase, 16_000),
    release("gpt-4o-audio-preview", O200kBase, 128_000),
    release("gpt-4o-mini-audio-preview", O200kBase, 128_000),
    release("gpt-4o-transcribe", O200kBase, 16_000),
    release("gpt-4o-transcribe-diarize", O200kBase, 16_000),
    release("gpt-4o-mini-transcribe", O200kBase, 16_000),
    // The TTS model reference gives a text input limit.
    release("gpt-4o-mini-tts", O200kBase, 2_000),
    release("gpt-4-turbo", Cl100kBase, 128_000),
    exact("gpt-4-turbo-preview", Cl100kBase, Some(128_000)),
    exact("gpt-4-vision-preview", Cl100kBase, Some(128_000)),
    exact("gpt-4-32k", Cl100kBase, Some(32_768)),
    exact("gpt-4.1", O200kBase, None),
    exact("gpt-4o", O200kBase, None),
    exact("gpt-4", Cl100kBase, None),
    exact("gpt-3.5-turbo-instruct", Cl100kBase, Some(4096)),
    exact("gpt-3.5-turbo-0301", Cl100kBase, Some(4096)),
    exact("gpt-3.5-turbo-0613", Cl100kBase, Some(4096)),
    exact("gpt-3.5-turbo", Cl100kBase, None),
    exact("gpt-3.5", Cl100kBase, None),      // Common shorthand
    exact("gpt-35-turbo", Cl100kBase, None), // Azure deployment name
    // base
    exact("davinci-002", Cl100kBase, Some(16_384)),
    exact("babbage-002", Cl100kBase, Some(16_384)),
    // https://developers.openai.com/api/docs/guides/embeddings
    exact("text-embedding-ada-002", Cl100kBase, None),
    exact("text-embedding-3-small", Cl100kBase, Some(8192)),
    exact("text-embedding-3-large", Cl100kBase, Some(8192)),
    // DEPRECATED MODELS
    // text (DEPRECATED)
    exact("text-davinci-003", P50kBase, None),
    exact("text-davinci-002", P50kBase, None),
    exact("text-davinci-001", R50kBase, None),
    exact("text-curie-001", R50kBase, None),
    exact("text-babbage-001", R50kBase, None),
    exact("text-ada-001", R50kBase, None),
    exact("davinci", R50kBase, None),
    exact("curie", R50kBase, None),
    exact("babbage", R50kBase, None),
    exact("ada", R50kBase, None),
    // code (DEPRECATED)
    exact("code-davinci-002", P50kBase, None),
    exact("code-davinci-001", P50kBase, None),
    exact("code-cushman-002", P50kBase, None),
    exact("code-cushman-001", P50kBase, None),
    exact("davinci-codex", P50kBase, None),
    exact("cushman-codex", P50kBase, None),
    // edit (DEPRECATED)
    exact("text-davinci-edit-001", P50kEdit, None),
    exact("code-davinci-edit-001", P50kEdit, None),
    // old embeddings (DEPRECATED)
    exact("text-similarity-davinci-001", R50kBase, None),
    exact("text-similarity-curie-001", R50kBase, None),
    exact("text-similarity-babbage-001", R50kBase, None),
    exact("text-similarity-ada-001", R50kBase, None),
    exact("text-search-davinci-doc-001", R50kBase, None),
    exact("text-search-curie-doc-001", R50kBase, None),
    exact("text-search-babbage-doc-001", R50kBase, None),
    exact("text-search-ada-doc-001", R50kBase, None),
    exact("code-search-babbage-code-001", R50kBase, None),
    exact("code-search-ada-code-001", R50kBase, None),
    // https://github.com/openai/gpt-2/blob/master/src/model.py (n_ctx)
    exact("gpt2", Gpt2, Some(1024)),
    exact("gpt-2", Gpt2, Some(1024)), // Maintains consistency with gpt-4
    // Local extensions with the original GPT-2 vocabulary and merge rules.
    exact("EleutherAI/gpt-neo-125m", Gpt2, Some(2048)),
    exact("EleutherAI/gpt-neo-1.3B", Gpt2, Some(2048)),
    exact("EleutherAI/gpt-neo-2.7B", Gpt2, Some(2048)),
];

// Upstream tokenizer prefixes. Do not infer a tokenizer from context size.
pub(super) const TOKENIZER_PREFIXES: &[(&str, Tokenizer)] = &[
    ("o1-", O200kBase),
    ("o3-", O200kBase),
    ("o4-mini-", O200kBase),
    // chat
    ("gpt-5", O200kBase),
    ("gpt-4.5-", O200kBase),
    ("gpt-4.1-", O200kBase),
    ("chatgpt-4o-", O200kBase),
    ("gpt-4o-", O200kBase),         // e.g., gpt-4o-2024-05-13
    ("gpt-4-", Cl100kBase),         // e.g., gpt-4-0314, etc., plus gpt-4-32k
    ("gpt-3.5-turbo-", Cl100kBase), // e.g, gpt-3.5-turbo-0301, -0401, etc.
    ("gpt-35-turbo-", Cl100kBase),  // Azure deployment name
    ("gpt-oss-", O200kHarmony),
    // Local extensions
    ("gpt-6-", O200kBase),
    ("gpt-6.", O200kBase),
    ("codex-mini", O200kBase),
];

// These compatibility rules also cover model names with no registered encoding.
// The longest matching prefix wins regardless of row order.
pub(super) const CONTEXT_PREFIXES: &[(&str, usize)] = &[
    ("gpt-6-", 1_050_000),
    ("gpt-6.", 1_050_000),
    ("gpt-5", 400_000),
    ("gpt-5.4", 1_050_000),
    ("gpt-5.4-mini", 400_000),
    ("gpt-5.4-nano", 400_000),
    ("gpt-5.3-codex-spark", 128_000),
    ("codex-mini", 200_000),
    ("gpt-oss", 131_072),
    ("o1", 200_000),
    ("o1-mini", 128_000),
    ("o1-preview", 128_000),
    ("o3", 200_000),
    ("o4", 200_000),
    ("gpt-4", 8192),
    ("gpt-4.1", 1_047_576),
    ("chatgpt-4o", 128_000),
    ("gpt-4o", 128_000),
    ("gpt-4.5", 128_000),
    ("gpt-4-turbo-", 128_000),
    ("gpt-4-0125", 128_000),
    ("gpt-4-1106", 128_000),
    ("gpt-4-32k", 32_768),
    ("gpt-3.5", 16_385),
    ("gpt-35-turbo", 16_385),
    ("gpt-3.5-turbo-instruct", 4096),
    ("gpt-35-turbo-instruct", 4096),
    ("text-davinci-002", 4097),
    ("text-davinci-003", 4097),
    ("ada", 2049),
    ("babbage", 2049),
    ("curie", 2049),
    ("davinci", 2049),
    ("code-cushman-001", 2048),
    ("code-davinci-002", 8001),
    ("text-ada-001", 2049),
    ("text-babbage-001", 2049),
    ("text-curie-001", 2049),
    ("text-embedding-ada-002", 8192),
];

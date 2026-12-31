//! The only boundary between the command line and the tokenizer library.

use anyhow::{Result, anyhow};
use tiktoken_rs::tokenizer::{Tokenizer, get_tokenizer};

const ENCODINGS: &[(&str, Tokenizer)] = &[
    ("cl100k_base", Tokenizer::Cl100kBase),
    ("o200k_base", Tokenizer::O200kBase),
    ("o200k_harmony", Tokenizer::O200kHarmony),
    ("p50k_base", Tokenizer::P50kBase),
    ("p50k_edit", Tokenizer::P50kEdit),
    ("r50k_base", Tokenizer::R50kBase),
];

pub trait Codec {
    fn count(&self, text: &str) -> usize;
    fn encode(&self, text: &str) -> Vec<u32>;
    fn decode(&self, ids: &[u32]) -> Result<String>;
}

impl Codec for &tiktoken_rs::CoreBPE {
    fn count(&self, text: &str) -> usize {
        self.count_ordinary(text)
    }

    fn encode(&self, text: &str) -> Vec<u32> {
        self.encode_ordinary(text)
    }

    fn decode(&self, ids: &[u32]) -> Result<String> {
        tiktoken_rs::CoreBPE::decode(self, ids)
    }
}

pub trait Engine {
    fn codec(&self, encoding: &str) -> Result<impl Codec>;
    fn encoding_for_model(&self, model: &str) -> Result<&'static str>;
    fn encodings(&self) -> impl Iterator<Item = &'static str>;
    fn context_size(&self, model: &str) -> Option<usize>;
    fn estimated_from(&self, model: &str) -> Option<&'static str>;
    fn models(&self) -> impl Iterator<Item = &'static str>;
}

pub struct Tiktoken;

impl Engine for Tiktoken {
    fn codec(&self, encoding: &str) -> Result<impl Codec> {
        let (_, tokenizer) = ENCODINGS
            .iter()
            .find(|(name, _)| *name == encoding)
            .ok_or_else(|| {
                anyhow!("unknown encoding {encoding:?}. See `tiktoken get encodings`")
            })?;
        tiktoken_rs::bpe_for_tokenizer(*tokenizer)
    }

    fn encoding_for_model(&self, model: &str) -> Result<&'static str> {
        let tokenizer = match get_tokenizer(model) {
            Some(Tokenizer::Gpt2) => Tokenizer::R50kBase,
            Some(tokenizer) => tokenizer,
            None => {
                return Err(anyhow!(
                    "unknown model {model:?}. See `tiktoken get models`"
                ));
            }
        };
        ENCODINGS
            .iter()
            .find(|(_, value)| *value == tokenizer)
            .map(|(name, _)| *name)
            .ok_or_else(|| anyhow!("missing CLI encoding for {tokenizer:?}"))
    }

    fn encodings(&self) -> impl Iterator<Item = &'static str> {
        ENCODINGS.iter().map(|(name, _)| *name)
    }

    fn context_size(&self, model: &str) -> Option<usize> {
        tiktoken_rs::model::get_context_size(model)
    }

    fn estimated_from(&self, model: &str) -> Option<&'static str> {
        tiktoken_rs::model::estimated_from(model)
    }

    fn models(&self) -> impl Iterator<Item = &'static str> {
        tiktoken_rs::tokenizer::model_names()
    }
}

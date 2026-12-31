//! The only boundary between the command line and the tokenizer library.

use anyhow::Result;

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
    fn codec(&self, model: &str) -> Result<impl Codec>;
    fn context_size(&self, model: &str) -> Option<usize>;
    fn estimated_from(&self, model: &str) -> Option<&'static str>;
    fn models(&self) -> impl Iterator<Item = &'static str>;
}

pub struct Tiktoken;

impl Engine for Tiktoken {
    fn codec(&self, model: &str) -> Result<impl Codec> {
        tiktoken_rs::bpe_for_model(model)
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

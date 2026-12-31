//! The only boundary between the command line and the tokenizer library.

use anyhow::Result;

pub trait Engine {
    fn counter(&self, model: &str) -> Result<impl Fn(&str) -> usize>;
    fn context_size(&self, model: &str) -> Option<usize>;
    fn estimated_from(&self, model: &str) -> Option<&'static str>;
    fn models(&self) -> impl Iterator<Item = &'static str>;
}

pub struct Tiktoken;

impl Engine for Tiktoken {
    fn counter(&self, model: &str) -> Result<impl Fn(&str) -> usize> {
        let bpe = tiktoken_rs::bpe_for_model(model)?;
        Ok(move |text: &str| bpe.count_ordinary(text))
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

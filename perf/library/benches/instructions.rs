mod common;

use common::{
    Corpus::*,
    Encoding::{self, *},
    Input, LIMIT, messages,
};
use gungraun::{library_benchmark, library_benchmark_group, main};
use std::hint::black_box;
use tiktoken_rs::{ChatCompletionRequestMessage, CoreBPE, num_tokens_from_messages};

#[library_benchmark]
#[bench::cl100k(Cl100k)]
#[bench::o200k(O200k)]
fn init(encoding: Encoding) -> CoreBPE {
    encoding.build()
}

#[library_benchmark]
#[bench::cl100k(Cl100k.input(Mixed))]
#[bench::o200k(O200k.input(Mixed))]
#[bench::cl100k_256(Cl100k.input(Mixed256))]
#[bench::o200k_256(O200k.input(Mixed256))]
#[bench::cl100k_coding(Cl100k.input(Coding))]
#[bench::o200k_coding(O200k.input(Coding))]
#[bench::cl100k_i18n(Cl100k.input(I18n))]
#[bench::o200k_i18n(O200k.input(I18n))]
#[bench::cl100k_office(Cl100k.input(Office))]
#[bench::o200k_office(O200k.input(Office))]
fn count(input: &Input) -> usize {
    input.bpe.count_ordinary(black_box(input.text))
}

#[library_benchmark]
#[bench::cl100k(Cl100k.input(Mixed))]
#[bench::o200k(O200k.input(Mixed))]
#[bench::cl100k_256(Cl100k.input(Mixed256))]
#[bench::o200k_256(O200k.input(Mixed256))]
#[bench::cl100k_coding(Cl100k.input(Coding))]
#[bench::o200k_coding(O200k.input(Coding))]
#[bench::cl100k_i18n(Cl100k.input(I18n))]
#[bench::o200k_i18n(O200k.input(I18n))]
#[bench::cl100k_office(Cl100k.input(Office))]
#[bench::o200k_office(O200k.input(Office))]
fn encode(input: &Input) -> Vec<u32> {
    input.bpe.encode_ordinary(black_box(input.text))
}

#[library_benchmark]
#[bench::cl100k(Cl100k.input(Mixed))]
#[bench::o200k(O200k.input(Mixed))]
#[bench::cl100k_256(Cl100k.input(Mixed256))]
#[bench::o200k_256(O200k.input(Mixed256))]
#[bench::cl100k_coding(Cl100k.input(Coding))]
#[bench::o200k_coding(O200k.input(Coding))]
#[bench::cl100k_i18n(Cl100k.input(I18n))]
#[bench::o200k_i18n(O200k.input(I18n))]
#[bench::cl100k_office(Cl100k.input(Office))]
#[bench::o200k_office(O200k.input(Office))]
fn decode(input: &Input) -> String {
    input.bpe.decode(black_box(&input.tokens)).unwrap()
}

#[library_benchmark]
#[bench::cl100k(Cl100k.input(Mixed))]
#[bench::o200k(O200k.input(Mixed))]
fn special(input: &Input) -> Vec<u32> {
    input.bpe.encode_with_special_tokens(black_box(input.text))
}

#[library_benchmark]
#[bench::cl100k_1(Cl100k.bounded(1))]
#[bench::cl100k_32(Cl100k.bounded(32))]
#[bench::cl100k_256(Cl100k.bounded(256))]
#[bench::cl100k_2048(Cl100k.bounded(2048))]
#[bench::o200k_1(O200k.bounded(1))]
#[bench::o200k_32(O200k.bounded(32))]
#[bench::o200k_256(O200k.bounded(256))]
#[bench::o200k_2048(O200k.bounded(2048))]
fn bounded((bpe, text): (&CoreBPE, &str)) -> Option<usize> {
    bpe.count_ordinary_up_to(black_box(text), LIMIT)
}

#[library_benchmark]
#[bench::cl100k_99(Cl100k.merge(99))]
#[bench::cl100k_100(Cl100k.merge(100))]
#[bench::cl100k_101(Cl100k.merge(101))]
#[bench::cl100k_1024(Cl100k.merge(1024))]
#[bench::cl100k_2048(Cl100k.merge(2048))]
#[bench::cl100k_4096(Cl100k.merge(4096))]
#[bench::o200k_99(O200k.merge(99))]
#[bench::o200k_100(O200k.merge(100))]
#[bench::o200k_101(O200k.merge(101))]
#[bench::o200k_1024(O200k.merge(1024))]
#[bench::o200k_2048(O200k.merge(2048))]
#[bench::o200k_4096(O200k.merge(4096))]
fn merge((bpe, text): (&CoreBPE, &str)) -> Vec<u32> {
    bpe.encode_ordinary(black_box(text))
}

#[library_benchmark]
#[bench::gpt4o(messages())]
fn chat(input: &[ChatCompletionRequestMessage]) -> usize {
    num_tokens_from_messages("gpt-4o", black_box(input)).unwrap()
}

library_benchmark_group!(
    name = tokenizer,
    benchmarks = [init, count, encode, decode, special, bounded, merge, chat]
);
main!(library_benchmark_groups = tokenizer);

mod common;

use common::{
    Corpus::{self, *},
    Encoding::{self, *},
    LIMIT, messages,
};
use divan::{AllocProfiler, Bencher, black_box};
use tiktoken_rs::num_tokens_from_messages;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn documents() -> impl Iterator<Item = (Encoding, Corpus)> {
    [Cl100k, O200k]
        .into_iter()
        .flat_map(|enc| [Mixed, Mixed256, Coding, I18n, Office].map(move |doc| (enc, doc)))
}

fn main() {
    divan::main();
}

#[divan::bench(args = [Cl100k, O200k], sample_count = 5, sample_size = 1)]
fn init(encoding: Encoding) -> tiktoken_rs::CoreBPE {
    encoding.build()
}

#[divan::bench(args = documents())]
fn count(bencher: Bencher, (encoding, corpus): (Encoding, Corpus)) {
    let input = encoding.input(corpus);
    bencher.bench(|| input.bpe.count_ordinary(black_box(input.text)));
}

#[divan::bench(args = documents())]
fn encode(bencher: Bencher, (encoding, corpus): (Encoding, Corpus)) {
    let input = encoding.input(corpus);
    bencher.bench(|| input.bpe.encode_ordinary(black_box(input.text)));
}

#[divan::bench(args = documents())]
fn decode(bencher: Bencher, (encoding, corpus): (Encoding, Corpus)) {
    let input = encoding.input(corpus);
    bencher.bench(|| input.bpe.decode(black_box(&input.tokens)).unwrap());
}

#[divan::bench(args = [Cl100k, O200k])]
fn special(bencher: Bencher, encoding: Encoding) {
    let input = encoding.input(Mixed);
    bencher.bench(|| input.bpe.encode_with_special_tokens(black_box(input.text)));
}

#[divan::bench(args = [Cl100k, O200k], consts = [1, 32, 256, 2048])]
fn bounded<const COPIES: usize>(bencher: Bencher, encoding: Encoding) {
    let (bpe, text) = encoding.bounded(COPIES);
    bencher.bench(|| bpe.count_ordinary_up_to(black_box(text), LIMIT));
}

#[divan::bench(args = [Cl100k, O200k], consts = [99, 100, 101, 1024, 2048, 4096])]
fn merge<const BYTES: usize>(bencher: Bencher, encoding: Encoding) {
    let (bpe, text) = encoding.merge(BYTES);
    bencher.bench(|| bpe.encode_ordinary(black_box(text)));
}

#[divan::bench]
fn chat(bencher: Bencher) {
    let input = messages();
    bencher.bench(|| num_tokens_from_messages("gpt-4o", black_box(input)).unwrap());
}

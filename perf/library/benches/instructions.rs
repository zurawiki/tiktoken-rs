mod common;

use common::{CL100K, Input, O200K, TEXT};
use gungraun::{library_benchmark, library_benchmark_group, main};
use std::hint::black_box;

#[library_benchmark]
#[bench::cl100k(&*CL100K)]
#[bench::o200k(&*O200K)]
fn count(input: &Input) -> usize {
    input.bpe.count_ordinary(black_box(TEXT))
}

#[library_benchmark]
#[bench::cl100k(&*CL100K)]
#[bench::o200k(&*O200K)]
fn encode(input: &Input) -> Vec<u32> {
    input.bpe.encode_ordinary(black_box(TEXT))
}

#[library_benchmark]
#[bench::cl100k(&*CL100K)]
#[bench::o200k(&*O200K)]
fn decode(input: &Input) -> String {
    input.bpe.decode(black_box(&input.tokens)).unwrap()
}

library_benchmark_group!(name = tokenizer, benchmarks = [count, encode, decode]);
main!(library_benchmark_groups = tokenizer);

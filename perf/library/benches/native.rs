mod common;

use common::{CL100K, Input, O200K, TEXT};
use divan::{AllocProfiler, Bencher, black_box};

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[derive(Clone, Copy, Debug)]
enum Encoding {
    Cl100k,
    O200k,
}

use Encoding::*;

impl Encoding {
    fn input(self) -> &'static Input {
        match self {
            Cl100k => &CL100K,
            O200k => &O200K,
        }
    }
}

#[divan::bench(args = [Cl100k, O200k])]
fn count(bencher: Bencher, encoding: Encoding) {
    let input = encoding.input();
    bencher.bench(|| input.bpe.count_ordinary(black_box(TEXT)));
}

#[divan::bench(args = [Cl100k, O200k])]
fn encode(bencher: Bencher, encoding: Encoding) {
    let input = encoding.input();
    bencher.bench(|| input.bpe.encode_ordinary(black_box(TEXT)));
}

#[divan::bench(args = [Cl100k, O200k])]
fn decode(bencher: Bencher, encoding: Encoding) {
    let input = encoding.input();
    bencher.bench(|| input.bpe.decode(black_box(&input.tokens)).unwrap());
}

use gungraun::{Command, binary_benchmark, binary_benchmark_group, main};

#[binary_benchmark]
#[bench::count_cl100k("count", "cl100k_base")]
#[bench::encode_cl100k("encode", "cl100k_base")]
#[bench::decode_cl100k("decode", "cl100k_base")]
#[bench::count_o200k("count", "o200k_base")]
#[bench::encode_o200k("encode", "o200k_base")]
#[bench::decode_o200k("decode", "o200k_base")]
fn tiktoken(verb: &str, encoding: &str) -> Command {
    let binary =
        std::env::var_os("TIKTOKEN_BIN").unwrap_or_else(|| "../../target/release/tiktoken".into());
    let mut cmd = Command::new(binary);
    cmd.args([verb, "-e", encoding]);
    if verb == "encode" {
        cmd.args(["-o", "json"]);
    }
    if verb == "decode" {
        cmd.arg(format!("../fixtures/{encoding}.json"));
    } else {
        cmd.arg("../fixtures/mixed.txt");
    }
    cmd.build()
}

binary_benchmark_group!(name = cli, benchmarks = tiktoken);
main!(binary_benchmark_groups = cli);

use serde_json::{Value, json};
use std::hint::black_box;
#[cfg(not(any(feature = "dhat", feature = "valgrind-requests")))]
use std::time::Instant;
use tiktoken_rs::{
    ChatCompletionRequestMessage, CoreBPE, cl100k_base, num_tokens_from_messages, o200k_base,
};

const MIXED: &str = include_str!("../fixtures/mixed.txt");

#[cfg(not(any(feature = "dhat", feature = "valgrind-requests")))]
fn sample<T>(mut run: impl FnMut() -> T) -> (T, Value) {
    let mut times = [0; 9];
    for elapsed in &mut times {
        let start = Instant::now();
        let output = black_box(run());
        *elapsed = start.elapsed().as_nanos();
        drop(output);
    }
    times.sort_unstable();
    (run(), json!({"ns": times[4]}))
}

fn suite(results: &mut Value, name: &str, build: impl Fn() -> CoreBPE, ids: &str) {
    let expected: Vec<u32> = serde_json::from_str(ids).unwrap();
    let (bpe, metrics) = sample(build);
    results[format!("lib/{name}/init")] = metrics;
    assert_eq!(bpe.encode_ordinary(MIXED), expected);

    // Validate and warm each path before taking a sample. Keep result checks
    // and the destruction of the returned value outside the measured region.
    macro_rules! case {
        ($label:expr, $run:expr) => {{
            let reference = $run;
            let (output, metrics) = sample(|| $run);
            assert_eq!(output, reference);
            results[format!("lib/{name}/{}", $label)] = metrics;
            output
        }};
    }

    let text = MIXED.repeat(256);
    let tokens = case!("encode", bpe.encode_ordinary(black_box(&text)));
    assert_eq!(
        case!("decode", bpe.decode(black_box(&tokens)).unwrap()),
        text
    );
    assert_eq!(
        case!("count", bpe.count_ordinary(black_box(&text))),
        tokens.len()
    );
    let special = case!("special", bpe.encode_with_special_tokens(black_box(MIXED)));
    assert_eq!(bpe.decode(&special).unwrap(), MIXED);

    for copies in [32, 256, 2048] {
        let input = MIXED.repeat(copies);
        assert_eq!(
            case!(
                format!("limit300/{copies}"),
                bpe.count_ordinary_up_to(black_box(&input), 300)
            ),
            None
        );
    }
    assert_eq!(
        case!("limit-fit", bpe.count_ordinary_up_to(black_box(MIXED), 300)),
        Some(expected.len())
    );

    for bytes in [99, 100, 101, 1024, 2048, 4096] {
        let input = "x".repeat(bytes);
        let tokens = case!(
            format!("merge/{bytes}"),
            bpe.encode_ordinary(black_box(&input))
        );
        assert_eq!(bpe.decode(&tokens).unwrap(), input);
    }
}

fn main() {
    let mut results = json!({});
    suite(
        &mut results,
        "cl100k_base",
        || cl100k_base().unwrap(),
        include_str!("../fixtures/cl100k_base.json"),
    );
    suite(
        &mut results,
        "o200k_base",
        || o200k_base().unwrap(),
        include_str!("../fixtures/o200k_base.json"),
    );
    let messages = [ChatCompletionRequestMessage {
        role: "user".into(),
        content: Some(MIXED.into()),
        ..Default::default()
    }];
    let chat = || num_tokens_from_messages("gpt-4o", black_box(&messages)).unwrap();
    let expected = chat();
    let (count, metrics) = sample(chat);
    assert_eq!(count, expected);
    results["lib/o200k_base/chat"] = metrics;
    println!("{results:#}");
}

#[cfg(feature = "dhat")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[cfg(feature = "dhat")]
fn sample<T>(mut run: impl FnMut() -> T) -> (T, Value) {
    // The process is single-threaded. Only allocations made by this call
    // enter this profile. Capture live output before returning to the caller.
    let profiler = dhat::Profiler::builder()
        .testing()
        .trim_backtraces(Some(0))
        .build();
    let output = black_box(run());
    let stats = dhat::HeapStats::get();
    drop(profiler);
    (
        output,
        json!({
            "allocations": stats.total_blocks,
            "allocated_bytes": stats.total_bytes,
            "peak_heap_bytes": stats.max_bytes,
            "live_bytes": stats.curr_bytes,
        }),
    )
}

#[cfg(all(feature = "valgrind-requests", not(feature = "dhat")))]
fn sample<T>(mut run: impl FnMut() -> T) -> (T, Value) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use valgrind_requests::{callgrind, valgrind};

    // Callgrind numbers client-request dumps from one in this process.
    static PART: AtomicUsize = AtomicUsize::new(1);
    assert_ne!(
        valgrind::running_on_valgrind(),
        0,
        "use perf/instructions.py"
    );
    callgrind::start_instrumentation();
    callgrind::zero_stats();
    let output = black_box(run());
    callgrind::dump_stats();
    callgrind::stop_instrumentation();
    (
        output,
        json!({"part": PART.fetch_add(1, Ordering::Relaxed)}),
    )
}

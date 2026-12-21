//! Preallocated zero-hot-alloc pinned baseline benchmark for `libfixmath_gedk`.
//!
//! Run with:
//! `taskset -c 0 cargo run --offline --release --bin bench_libfixmath`

use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use libfixmath_gedk::dsp::{
    Fix16, fix16_atan2_slice, fix16_cos_slice, fix16_div_slice, fix16_exp_slice, fix16_fft,
    fix16_lerp16_slice, fix16_log_slice, fix16_log2_slice, fix16_mul_slice, fix16_sadd_slice,
    fix16_sdiv_slice, fix16_sin_slice, fix16_sqrt_slice, fix16_ssub_slice,
};

const WARMUP_ROUNDS: usize = 10;
const BENCH_ROUNDS: usize = 51;

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("oracle")
}

fn read_i32_le(rel: &str) -> Vec<i32> {
    let bytes = fs::read(oracle_dir().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    bytes
        .chunks_exact(4)
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn read_u8(rel: &str) -> Vec<u8> {
    fs::read(oracle_dir().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn stats_ns(samples: &mut [u64]) -> (f64, f64, f64) {
    samples.sort_unstable();
    let n = samples.len();
    let min = samples[0] as f64;
    let median = samples[n / 2] as f64;
    let p99 = samples[((n * 99) / 100).min(n - 1)] as f64;
    (min, median, p99)
}

fn bench_kernel<F: FnMut()>(name: &str, iters_per_round: usize, mut f: F) -> f64 {
    for _ in 0..WARMUP_ROUNDS {
        for _ in 0..iters_per_round {
            f();
        }
    }
    let mut samples = Vec::with_capacity(BENCH_ROUNDS);
    for _ in 0..BENCH_ROUNDS {
        let t0 = Instant::now();
        for _ in 0..iters_per_round {
            f();
        }
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        samples.push(elapsed_ns / iters_per_round as u64);
    }
    let (min_ns, med_ns, p99_ns) = stats_ns(&mut samples);
    println!(
        "{name:<28} iters/rnd={iters_per_round:<4} min={min_ns:>10.1} ns  median={med_ns:>10.1} ns ({:>7.2} us)  p99={p99_ns:>10.1} ns",
        med_ns / 1000.0
    );
    med_ns
}

fn main() {
    println!(
        "libfixmath_gedk baseline benchmark (backend=rust, warmup={WARMUP_ROUNDS}, rounds={BENCH_ROUNDS}, hot_allocs=0)"
    );

    // Preload and unpack all oracle inputs outside timed loops.
    let arith_pairs = read_i32_le("inputs/arith_pairs_4096.bin");
    let n = arith_pairs.len() / 2;
    let mut arith_a = Vec::with_capacity(n);
    let mut arith_b = Vec::with_capacity(n);
    for c in arith_pairs.chunks_exact(2) {
        arith_a.push(c[0]);
        arith_b.push(c[1]);
    }

    let lerp_triples = read_i32_le("inputs/lerp16_4096.bin");
    let n_lerp = lerp_triples.len() / 3;
    let mut lerp_a = Vec::with_capacity(n_lerp);
    let mut lerp_b = Vec::with_capacity(n_lerp);
    let mut lerp_f = Vec::with_capacity(n_lerp);
    for c in lerp_triples.chunks_exact(3) {
        lerp_a.push(c[0]);
        lerp_b.push(c[1]);
        lerp_f.push(c[2] as u16);
    }

    let sqrt_in = read_i32_le("inputs/sqrt_4096.bin");
    let trig_angles = read_i32_le("inputs/trig_angles_4096.bin");

    let atan2_pairs = read_i32_le("inputs/atan2_pairs_4096.bin");
    let n_atan2 = atan2_pairs.len() / 2;
    let mut atan2_y = Vec::with_capacity(n_atan2);
    let mut atan2_x = Vec::with_capacity(n_atan2);
    for c in atan2_pairs.chunks_exact(2) {
        atan2_y.push(c[0]);
        atan2_x.push(c[1]);
    }

    let exp_in = read_i32_le("inputs/exp_4096.bin");
    let log_in = read_i32_le("inputs/log_4096.bin");

    let fft256_in = read_u8("inputs/fft_256_chirp.u8.bin");
    let fft1024_in = read_u8("inputs/fft_1024_chirp.u8.bin");

    // Preallocate all output buffers once (zero hot-path allocations).
    let mut out_sadd: Vec<Fix16> = vec![0; n];
    let mut out_ssub: Vec<Fix16> = vec![0; n];
    let mut out_mul: Vec<Fix16> = vec![0; n];
    let mut out_lerp: Vec<Fix16> = vec![0; n_lerp];

    let mut out_sqrt: Vec<Fix16> = vec![0; sqrt_in.len()];
    let mut out_div: Vec<Fix16> = vec![0; n];
    let mut out_sdiv: Vec<Fix16> = vec![0; n];

    let mut out_sin: Vec<Fix16> = vec![0; trig_angles.len()];
    let mut out_cos: Vec<Fix16> = vec![0; trig_angles.len()];
    let mut out_atan2: Vec<Fix16> = vec![0; n_atan2];
    let mut out_exp: Vec<Fix16> = vec![0; exp_in.len()];
    let mut out_log: Vec<Fix16> = vec![0; log_in.len()];
    let mut out_log2: Vec<Fix16> = vec![0; log_in.len()];

    let mut fft256_re: Vec<Fix16> = vec![0; 256];
    let mut fft256_im: Vec<Fix16> = vec![0; 256];
    let mut fft1024_re: Vec<Fix16> = vec![0; 1024];
    let mut fft1024_im: Vec<Fix16> = vec![0; 1024];

    let mut sum_med_ns = 0.0_f64;

    sum_med_ns += bench_kernel("arith_batch_4096", 64, || {
        fix16_sadd_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_sadd),
        );
        fix16_ssub_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_ssub),
        );
        fix16_mul_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_mul),
        );
        fix16_lerp16_slice(
            black_box(&lerp_a),
            black_box(&lerp_b),
            black_box(&lerp_f),
            black_box(&mut out_lerp),
        );
    });

    sum_med_ns += bench_kernel("sqrt_div_batch_4096", 16, || {
        fix16_sqrt_slice(black_box(&sqrt_in), black_box(&mut out_sqrt));
        fix16_div_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_div),
        );
        fix16_sdiv_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_sdiv),
        );
    });

    sum_med_ns += bench_kernel("trig_batch_4096", 8, || {
        fix16_sin_slice(black_box(&trig_angles), black_box(&mut out_sin));
        fix16_cos_slice(black_box(&trig_angles), black_box(&mut out_cos));
        fix16_atan2_slice(
            black_box(&atan2_y),
            black_box(&atan2_x),
            black_box(&mut out_atan2),
        );
        fix16_exp_slice(black_box(&exp_in), black_box(&mut out_exp));
        fix16_log_slice(black_box(&log_in), black_box(&mut out_log));
        fix16_log2_slice(black_box(&log_in), black_box(&mut out_log2));
    });

    sum_med_ns += bench_kernel("fix16_fft_256", 64, || {
        fix16_fft(
            black_box(&fft256_in),
            black_box(&mut fft256_re),
            black_box(&mut fft256_im),
        );
    });

    sum_med_ns += bench_kernel("fix16_fft_1024", 16, || {
        fix16_fft(
            black_box(&fft1024_in),
            black_box(&mut fft1024_re),
            black_box(&mut fft1024_im),
        );
    });

    let _e2e_med_ns = bench_kernel("end_to_end", 4, || {
        fix16_sadd_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_sadd),
        );
        fix16_ssub_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_ssub),
        );
        fix16_mul_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_mul),
        );
        fix16_lerp16_slice(
            black_box(&lerp_a),
            black_box(&lerp_b),
            black_box(&lerp_f),
            black_box(&mut out_lerp),
        );
        fix16_sqrt_slice(black_box(&sqrt_in), black_box(&mut out_sqrt));
        fix16_div_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_div),
        );
        fix16_sdiv_slice(
            black_box(&arith_a),
            black_box(&arith_b),
            black_box(&mut out_sdiv),
        );
        fix16_sin_slice(black_box(&trig_angles), black_box(&mut out_sin));
        fix16_cos_slice(black_box(&trig_angles), black_box(&mut out_cos));
        fix16_atan2_slice(
            black_box(&atan2_y),
            black_box(&atan2_x),
            black_box(&mut out_atan2),
        );
        fix16_exp_slice(black_box(&exp_in), black_box(&mut out_exp));
        fix16_log_slice(black_box(&log_in), black_box(&mut out_log));
        fix16_log2_slice(black_box(&log_in), black_box(&mut out_log2));
        fix16_fft(
            black_box(&fft256_in),
            black_box(&mut fft256_re),
            black_box(&mut fft256_im),
        );
        fix16_fft(
            black_box(&fft1024_in),
            black_box(&mut fft1024_re),
            black_box(&mut fft1024_im),
        );
    });

    println!(
        "{:<28} median_sum={:>10.1} ns ({:>7.2} us)",
        "KERNELS_MEDIAN_SUM",
        sum_med_ns,
        sum_med_ns / 1000.0
    );
}

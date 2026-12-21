use std::fs;
use std::path::PathBuf;

use libfixmath_gedk::dsp::{
    Backend, Fix16, LibfixmathTelemetry, fix16_atan2_slice, fix16_cos_slice, fix16_div_slice,
    fix16_exp_slice, fix16_fft, fix16_lerp16_slice, fix16_log_slice, fix16_log2_slice,
    fix16_mul_slice, fix16_sadd_slice, fix16_sdiv_slice, fix16_sin_slice, fix16_sqrt_slice,
    fix16_ssub_slice,
};
use libfixmath_gedk::ui::LibfixmathView;

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../oracle")
}

fn read_i32_le(rel: &str) -> Vec<i32> {
    let bytes = fs::read(oracle_dir().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    assert_eq!(bytes.len() % 4, 0, "{rel} length not multiple of 4");
    bytes
        .chunks_exact(4)
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn read_u8(rel: &str) -> Vec<u8> {
    fs::read(oracle_dir().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn assert_exact_i32_parity(name: &str, actual: &[Fix16], expected: &[Fix16]) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{name}: length mismatch ({} vs {})",
        actual.len(),
        expected.len()
    );
    let mut max_lsb: u64 = 0;
    let mut diff_count: usize = 0;
    let mut first_diff: Option<(usize, i32, i32)> = None;
    for (i, (&a, &e)) in actual.iter().zip(expected.iter()).enumerate() {
        if a != e {
            diff_count += 1;
            let lsb = (a as i64 - e as i64).unsigned_abs();
            if lsb > max_lsb {
                max_lsb = lsb;
            }
            if first_diff.is_none() {
                first_diff = Some((i, a, e));
            }
        }
    }
    assert_eq!(
        diff_count, 0,
        "{name}: Regime A violation — {diff_count} diffs (max {max_lsb} LSB), first at {first_diff:?}"
    );
}

#[test]
fn parity_arith_binary_ops() {
    let pairs = read_i32_le("inputs/arith_pairs_4096.bin");
    assert_eq!(pairs.len() % 2, 0);
    let n = pairs.len() / 2;
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for c in pairs.chunks_exact(2) {
        a.push(c[0]);
        b.push(c[1]);
    }

    let mut out = vec![0i32; n];

    fix16_sadd_slice(&a, &b, &mut out);
    assert_exact_i32_parity(
        "fix16_sadd",
        &out,
        &read_i32_le("golden/fix16_sadd_4096.bin"),
    );

    fix16_ssub_slice(&a, &b, &mut out);
    assert_exact_i32_parity(
        "fix16_ssub",
        &out,
        &read_i32_le("golden/fix16_ssub_4096.bin"),
    );

    fix16_mul_slice(&a, &b, &mut out);
    assert_exact_i32_parity("fix16_mul", &out, &read_i32_le("golden/fix16_mul_4096.bin"));

    fix16_div_slice(&a, &b, &mut out);
    assert_exact_i32_parity("fix16_div", &out, &read_i32_le("golden/fix16_div_4096.bin"));

    fix16_sdiv_slice(&a, &b, &mut out);
    assert_exact_i32_parity(
        "fix16_sdiv",
        &out,
        &read_i32_le("golden/fix16_sdiv_4096.bin"),
    );
}

#[test]
fn parity_lerp16() {
    let triples = read_i32_le("inputs/lerp16_4096.bin");
    assert_eq!(triples.len() % 3, 0);
    let n = triples.len() / 3;
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    let mut fract = Vec::with_capacity(n);
    for c in triples.chunks_exact(3) {
        a.push(c[0]);
        b.push(c[1]);
        fract.push(c[2] as u16);
    }

    let mut out = vec![0i32; n];
    fix16_lerp16_slice(&a, &b, &fract, &mut out);
    assert_exact_i32_parity(
        "fix16_lerp16",
        &out,
        &read_i32_le("golden/fix16_lerp16_4096.bin"),
    );
}

#[test]
fn parity_sqrt() {
    let inputs = read_i32_le("inputs/sqrt_4096.bin");
    let mut out = vec![0i32; inputs.len()];
    fix16_sqrt_slice(&inputs, &mut out);
    assert_exact_i32_parity(
        "fix16_sqrt",
        &out,
        &read_i32_le("golden/fix16_sqrt_4096.bin"),
    );
}

#[test]
fn parity_trig_sin_cos_atan2() {
    let angles = read_i32_le("inputs/trig_angles_4096.bin");
    let mut out = vec![0i32; angles.len()];

    fix16_sin_slice(&angles, &mut out);
    assert_exact_i32_parity("fix16_sin", &out, &read_i32_le("golden/fix16_sin_4096.bin"));

    fix16_cos_slice(&angles, &mut out);
    assert_exact_i32_parity("fix16_cos", &out, &read_i32_le("golden/fix16_cos_4096.bin"));

    let atan2_pairs = read_i32_le("inputs/atan2_pairs_4096.bin");
    let n = atan2_pairs.len() / 2;
    let mut y = Vec::with_capacity(n);
    let mut x = Vec::with_capacity(n);
    for c in atan2_pairs.chunks_exact(2) {
        y.push(c[0]);
        x.push(c[1]);
    }
    let mut out_atan2 = vec![0i32; n];
    fix16_atan2_slice(&y, &x, &mut out_atan2);
    assert_exact_i32_parity(
        "fix16_atan2",
        &out_atan2,
        &read_i32_le("golden/fix16_atan2_4096.bin"),
    );
}

#[test]
fn parity_exp_log_log2() {
    let exp_in = read_i32_le("inputs/exp_4096.bin");
    let mut exp_out = vec![0i32; exp_in.len()];
    fix16_exp_slice(&exp_in, &mut exp_out);
    assert_exact_i32_parity(
        "fix16_exp",
        &exp_out,
        &read_i32_le("golden/fix16_exp_4096.bin"),
    );

    let log_in = read_i32_le("inputs/log_4096.bin");
    let mut log_out = vec![0i32; log_in.len()];
    fix16_log_slice(&log_in, &mut log_out);
    assert_exact_i32_parity(
        "fix16_log",
        &log_out,
        &read_i32_le("golden/fix16_log_4096.bin"),
    );

    let mut log2_out = vec![0i32; log_in.len()];
    fix16_log2_slice(&log_in, &mut log2_out);
    assert_exact_i32_parity(
        "fix16_log2",
        &log2_out,
        &read_i32_le("golden/fix16_log2_4096.bin"),
    );
}

#[test]
fn parity_fft_all_vectors() {
    let cases = [
        ("fft_64_multitone", 64usize),
        ("fft_256_chirp", 256usize),
        ("fft_1024_chirp", 1024usize),
        ("fft_256_silence", 256usize),
        ("fft_256_impulse", 256usize),
        ("fft_256_full_scale", 256usize),
    ];

    for (name, n) in cases {
        let input = read_u8(&format!("inputs/{name}.u8.bin"));
        assert_eq!(input.len(), n);
        let golden = read_i32_le(&format!("golden/{name}.out.bin"));
        assert_eq!(golden.len(), 2 * n);

        let mut real = vec![0i32; n];
        let mut imag = vec![0i32; n];
        fix16_fft(&input, &mut real, &mut imag);

        let mut packed = Vec::with_capacity(2 * n);
        packed.extend_from_slice(&real);
        packed.extend_from_slice(&imag);
        assert_exact_i32_parity(name, &packed, &golden);
    }
}

#[test]
fn ui_inspection_view_exercises_oracle_signal() {
    let chirp256 = read_u8("inputs/fft_256_chirp.u8.bin");
    let telemetry = LibfixmathTelemetry::from_fft256_signal(&chirp256);
    let view = LibfixmathView::new(telemetry, Backend::Rust);
    let lines = view.summary_lines();
    assert_eq!(lines.len(), 8);
    assert!(lines[0].contains("libfixmath GEDK"));
    assert!(telemetry.fft256_dc_real > 0);
}

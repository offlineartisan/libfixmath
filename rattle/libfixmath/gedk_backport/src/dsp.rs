//! Pure-Rust Regime A (`0 LSB` bit-exact) port of `PetteriAimonen/libfixmath`
//! (compiled with default overflow + rounding + 64-bit mul + hardware-div + `-DFIXMATH_NO_CACHE`),
//! with Bucket A algorithmic/layout/branchless/ILP optimizations backported from proved Rattle kernels.

/// Signed Q16.16 fixed-point value (`fix16_t = int32_t`).
pub type Fix16 = i32;

pub const FOUR_DIV_PI: Fix16 = 0x0001_45F3;
pub const NEG_FOUR_DIV_PI2: Fix16 = 0xFFFF_9840u32 as i32;
pub const X4_CORRECTION_COMPONENT: Fix16 = 0x0000_399A;
pub const PI_DIV_4: Fix16 = 0x0000_C90F;
pub const THREE_PI_DIV_4: Fix16 = 0x0002_5B2F;

pub const FIX16_MAXIMUM: Fix16 = 0x7FFF_FFFF;
pub const FIX16_MINIMUM: Fix16 = i32::MIN;
pub const FIX16_OVERFLOW: Fix16 = i32::MIN;

pub const FIX16_PI: Fix16 = 205_887;
pub const FIX16_E: Fix16 = 178_145;
pub const FIX16_ONE: Fix16 = 0x0001_0000;
pub const FIX16_EPS: Fix16 = 1;

/// Active compute backend identifier for telemetry and UI inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Rust,
}

impl Backend {
    pub const fn as_str(self) -> &'static str {
        match self {
            Backend::Rust => "rust",
        }
    }
}

/// Summary telemetry snapshot for the GEDK inspection view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LibfixmathTelemetry {
    pub sample_sin_pi_4: Fix16,
    pub sample_cos_pi_4: Fix16,
    pub sample_sqrt_two: Fix16,
    pub sample_exp_one: Fix16,
    pub sample_log_e: Fix16,
    pub sample_log2_two: Fix16,
    pub fft256_dc_real: Fix16,
    pub fft256_peak_bin: usize,
    pub fft256_peak_mag_sq: Fix16,
}

impl LibfixmathTelemetry {
    /// Computes a deterministic telemetry snapshot from a 256-sample `u8` signal.
    pub fn from_fft256_signal(signal: &[u8]) -> Self {
        let mut real = [0i32; 256];
        let mut imag = [0i32; 256];
        let n = signal.len().min(256);
        if n == 256 {
            fix16_fft(signal, &mut real, &mut imag);
        }
        let mut peak_bin = 0usize;
        let mut peak_mag_sq = 0i32;
        for bin in 1..128 {
            let re2 = fix16_smul(real[bin], real[bin]);
            let im2 = fix16_smul(imag[bin], imag[bin]);
            let mag_sq = fix16_sadd(re2, im2);
            if mag_sq > peak_mag_sq {
                peak_mag_sq = mag_sq;
                peak_bin = bin;
            }
        }
        Self {
            sample_sin_pi_4: fix16_sin(PI_DIV_4),
            sample_cos_pi_4: fix16_cos(PI_DIV_4),
            sample_sqrt_two: fix16_sqrt(fix16_from_int(2)),
            sample_exp_one: fix16_exp(FIX16_ONE),
            sample_log_e: fix16_log(FIX16_E),
            sample_log2_two: fix16_log2(fix16_from_int(2)),
            fft256_dc_real: real[0],
            fft256_peak_bin: peak_bin,
            fft256_peak_mag_sq: peak_mag_sq,
        }
    }
}

#[inline]
pub const fn fix16_from_int(a: i32) -> Fix16 {
    a.wrapping_mul(FIX16_ONE)
}

#[inline]
pub fn fix16_to_float(a: Fix16) -> f32 {
    (a as f32) / (FIX16_ONE as f32)
}

#[inline]
pub fn fix16_to_dbl(a: Fix16) -> f64 {
    (a as f64) / (FIX16_ONE as f64)
}

#[inline]
pub const fn fix16_abs(x: Fix16) -> Fix16 {
    if x < 0 {
        (0u32.wrapping_sub(x as u32)) as i32
    } else {
        x
    }
}

#[inline]
pub const fn fix_abs(x: Fix16) -> u32 {
    x.unsigned_abs()
}

#[inline]
pub const fn fix16_min(x: Fix16, y: Fix16) -> Fix16 {
    if x < y { x } else { y }
}

#[inline]
pub const fn fix16_max(x: Fix16, y: Fix16) -> Fix16 {
    if x > y { x } else { y }
}

#[inline]
pub const fn fix16_clamp(x: Fix16, lo: Fix16, hi: Fix16) -> Fix16 {
    fix16_min(fix16_max(x, lo), hi)
}

/// Addition with overflow detection (`fix16_add`).
#[inline]
pub const fn fix16_add(a: Fix16, b: Fix16) -> Fix16 {
    let ua = a as u32;
    let ub = b as u32;
    let sum = ua.wrapping_add(ub);

    if ((ua ^ ub) & 0x8000_0000) == 0 && ((ua ^ sum) & 0x8000_0000) != 0 {
        return FIX16_OVERFLOW;
    }
    sum as i32
}

/// Subtraction with overflow detection (`fix16_sub`).
#[inline]
pub const fn fix16_sub(a: Fix16, b: Fix16) -> Fix16 {
    let ua = a as u32;
    let ub = b as u32;
    let diff = ua.wrapping_sub(ub);

    if ((ua ^ ub) & 0x8000_0000) != 0 && ((ua ^ diff) & 0x8000_0000) != 0 {
        return FIX16_OVERFLOW;
    }
    diff as i32
}

/// Saturating Q16.16 addition (`fix16_sadd`, proved exact `i32::saturating_add`).
#[inline]
pub const fn fix16_sadd(a: Fix16, b: Fix16) -> Fix16 {
    a.saturating_add(b)
}

/// Saturating Q16.16 subtraction (`fix16_ssub`, proved exact `i32::saturating_sub`).
#[inline]
pub const fn fix16_ssub(a: Fix16, b: Fix16) -> Fix16 {
    a.saturating_sub(b)
}

/// Branchless Q16.16 multiplication with rounding and overflow sentinel (`fix16_mul`).
#[inline]
pub const fn fix16_mul(in_arg0: Fix16, in_arg1: Fix16) -> Fix16 {
    let prod = (in_arg0 as i64) * (in_arg1 as i64);
    let neg = prod >> 63;
    let upper = prod >> 47;
    if upper != neg {
        return FIX16_OVERFLOW;
    }
    let padj = prod.wrapping_add(neg);
    ((padj >> 16) + ((padj >> 15) & 1)) as i32
}

#[inline(always)]
const fn fix16_mul_no_ovf(a: Fix16, b: Fix16) -> Fix16 {
    let prod = (a as i64) * (b as i64);
    let padj = prod.wrapping_add(prod >> 63);
    ((padj >> 16) + ((padj >> 15) & 1)) as i32
}

/// Saturating Q16.16 multiplication (`fix16_smul`).
#[inline]
pub const fn fix16_smul(in_arg0: Fix16, in_arg1: Fix16) -> Fix16 {
    let result = fix16_mul(in_arg0, in_arg1);
    if result == FIX16_OVERFLOW {
        if (in_arg0 >= 0) == (in_arg1 >= 0) {
            FIX16_MAXIMUM
        } else {
            FIX16_MINIMUM
        }
    } else {
        result
    }
}

/// Q16.16 division with rounding and overflow sentinel (`fix16_div`, exact single `u64` div).
#[inline]
pub const fn fix16_div(a: Fix16, b: Fix16) -> Fix16 {
    if b == 0 {
        return FIX16_MINIMUM;
    }
    let num = (a.unsigned_abs() as u64) << 17;
    let den = b.unsigned_abs() as u64;
    let q17 = num / den;
    if q17 >= 0xFFFF_FFFF {
        return FIX16_OVERFLOW;
    }
    let res = ((q17 + 1) >> 1) as i32;
    if (a ^ b) < 0 { res.wrapping_neg() } else { res }
}

/// Exact `f64`-assisted Q16.16 division with ±1 integer verification (auto-vectorizes to `vdivpd`).
#[inline(always)]
fn fix16_div_f64_exact(a: Fix16, b: Fix16, saturating: bool) -> Fix16 {
    let abs_a = a.unsigned_abs() as u64;
    let abs_b = b.unsigned_abs() as u64;
    let b_zero = abs_b == 0;
    let den = if b_zero { 1 } else { abs_b };
    let num = abs_a << 17;

    let qf = ((a as f64).abs() * 131_072.0) / (if b_zero { 1.0 } else { (b as f64).abs() });
    let huge = qf >= 4_294_967_296.0;
    let q0 = if huge { 0u64 } else { qf as u32 as u64 };
    let q1 = if q0 * den > num { q0 - 1 } else { q0 };
    let q17 = if num - q1 * den >= den { q1 + 1 } else { q1 };

    let ovf = b_zero || huge || q17 >= 0xFFFF_FFFF;
    let mag_res = ((q17 + 1) >> 1) as i32;
    let normal = if (a ^ b) < 0 {
        mag_res.wrapping_neg()
    } else {
        mag_res
    };
    if ovf {
        if saturating {
            if (a ^ b) >= 0 {
                FIX16_MAXIMUM
            } else {
                FIX16_MINIMUM
            }
        } else {
            FIX16_OVERFLOW
        }
    } else {
        normal
    }
}

/// Saturating Q16.16 division (`fix16_sdiv`, exact single `u64` div).
#[inline]
pub const fn fix16_sdiv(in_arg0: Fix16, in_arg1: Fix16) -> Fix16 {
    if in_arg1 == 0 {
        return if (in_arg0 ^ in_arg1) >= 0 {
            FIX16_MAXIMUM
        } else {
            FIX16_MINIMUM
        };
    }
    let num = (in_arg0.unsigned_abs() as u64) << 17;
    let den = in_arg1.unsigned_abs() as u64;
    let q17 = num / den;
    if q17 >= 0xFFFF_FFFF {
        return if (in_arg0 ^ in_arg1) >= 0 {
            FIX16_MAXIMUM
        } else {
            FIX16_MINIMUM
        };
    }
    let res = ((q17 + 1) >> 1) as i32;
    if (in_arg0 ^ in_arg1) < 0 {
        res.wrapping_neg()
    } else {
        res
    }
}

/// Q16.16 linear interpolation with 16-bit unsigned fraction (`fix16_lerp16`).
#[inline]
pub const fn fix16_lerp16(in_arg0: Fix16, in_arg1: Fix16, in_fract: u16) -> Fix16 {
    let f = in_fract as i64;
    let temp_out = (in_arg0 as i64) * (65_536 - f) + (in_arg1 as i64) * f;
    (temp_out >> 16) as i32
}

/// Q16.16 square root (`fix16_sqrt`, hardware `f64::sqrt` + exact `u64` rounding verification).
#[inline]
pub fn fix16_sqrt(in_value: Fix16) -> Fix16 {
    let neg = in_value < 0;
    let abs_u = in_value.unsigned_abs() as u64;
    let x64 = abs_u << 16;
    let mut r = ((in_value as f64).abs() * 65_536.0).sqrt() as u32 as u64;
    if r * r > x64 {
        r -= 1;
    }
    if x64 - r * r > r {
        r += 1;
    }
    let res = r as i32;
    if neg { res.wrapping_neg() } else { res }
}

#[inline(always)]
const fn barrett_div_i32(x: i32, mul_k: u32, shift_k: u32) -> i32 {
    let sign = x >> 31;
    let ax = x.unsigned_abs() as u64;
    let q = ((ax * (mul_k as u64)) >> shift_k) as i32;
    (q ^ sign).wrapping_sub(sign)
}

#[inline(always)]
const fn div256_trunc_i32(x: i32) -> i32 {
    let sign = x >> 31;
    let ax = (x ^ sign).wrapping_sub(sign);
    let q = ax >> 8;
    (q ^ sign).wrapping_sub(sign)
}

#[inline(always)]
const fn reduce_angle(in_angle: Fix16) -> i32 {
    let turns = barrett_div_i32(in_angle, 2_734_259_989, 50);
    let rem = in_angle.wrapping_sub(turns.wrapping_mul(411_775));
    let mut angle = (rem << 8).wrapping_add(div256_trunc_i32(turns.wrapping_mul(10_991)));
    if angle > 52_707_179 {
        angle -= 105_414_357;
    } else if angle < -52_707_179 {
        angle += 105_414_357;
    }
    angle
}

#[inline(always)]
const fn fold_angle(mut angle: i32) -> Fix16 {
    if angle > 26_353_589 {
        angle = 52_707_179 - angle;
    } else if angle < -26_353_589 {
        angle = -52_707_179 - angle;
    }
    angle += if angle < 0 { -128 } else { 128 };
    div256_trunc_i32(angle)
}

#[inline(always)]
const fn fix16_sin_reduced(angle: i32) -> Fix16 {
    let x = fold_angle(angle);
    let x2 = fix16_mul_no_ovf(x, x);

    let mut out = x;
    let t3 = fix16_mul_no_ovf(x, x2);
    out -= barrett_div_i32(t3, 715_827_883, 32);
    let t5 = fix16_mul_no_ovf(t3, x2);
    out += barrett_div_i32(t5, 35_791_395, 32);
    let t7 = fix16_mul_no_ovf(t5, x2);
    out -= barrett_div_i32(t7, 13_634_817, 36);
    let t9 = fix16_mul_no_ovf(t7, x2);
    out += barrett_div_i32(t9, 3_029_960, 40);
    // x^11 / 39_916_800 is identically 0 over [-102_944, 102_944].

    if out > FIX16_ONE {
        FIX16_ONE
    } else if out < -FIX16_ONE {
        -FIX16_ONE
    } else {
        out
    }
}

/// Q16.16 sine (`fix16_sin`, zero-`idiv` Barrett range reduction + 4-term Taylor).
#[inline]
pub fn fix16_sin(in_angle: Fix16) -> Fix16 {
    fix16_sin_reduced(reduce_angle(in_angle))
}

/// Q16.16 cosine (`fix16_cos`).
#[inline]
pub fn fix16_cos(in_angle: Fix16) -> Fix16 {
    fix16_sin_reduced(26_353_589 - fix16_abs(reduce_angle(in_angle)))
}

/// Q16.16 two-argument arctangent (`fix16_atan2`).
#[inline]
pub fn fix16_atan2(in_y: Fix16, in_x: Fix16) -> Fix16 {
    if in_x == 0 && in_y == 0 {
        return 0;
    }

    let mut x = in_x;
    let mut y = in_y;
    let abs_x = in_x.unsigned_abs();
    let abs_y = in_y.unsigned_abs();

    if abs_x > (FIX16_MAXIMUM as u32) || abs_y > (FIX16_MAXIMUM as u32) - abs_x {
        if (abs_x >> 1) + (abs_y >> 1) > (FIX16_MAXIMUM as u32) {
            x /= 4;
            y /= 4;
        } else {
            x /= 2;
            y /= 2;
        }
    }

    let mask = y >> 31;
    let abs_in_y = y.wrapping_add(mask) ^ mask;

    let r = if in_x >= 0 {
        fix16_div_f64_exact(x - abs_in_y, x + abs_in_y, false)
    } else {
        fix16_div_f64_exact(x + abs_in_y, abs_in_y - x, false)
    };
    let r2 = fix16_mul_no_ovf(r, r);
    let r3 = fix16_mul_no_ovf(r2, r);
    let poly = fix16_mul_no_ovf(0x0000_3240, r3) - fix16_mul_no_ovf(0x0000_FB50, r);
    let mut angle = poly + if in_x >= 0 { PI_DIV_4 } else { THREE_PI_DIV_4 };

    if in_y < 0 {
        angle = -angle;
    }
    angle
}

/// Q16.16 arctangent (`fix16_atan`).
#[inline]
pub fn fix16_atan(x: Fix16) -> Fix16 {
    fix16_atan2(x, FIX16_ONE)
}

/// Unrolled zero-`idiv` positive Q16.16 exponential (`0 <= mag <= 681_390`).
#[inline(always)]
const fn exp_pos_fast(mag_in: u32) -> Fix16 {
    let mag = if mag_in > 681_390 {
        681_390u64
    } else {
        mag_in as u64
    };
    const LN2: u64 = 186_065_279;
    let k = (mag * 6_196_328_019) >> 48;
    let rem = (mag << 12) - k * LN2;
    let shift = (14 - k) as u32;

    let mut term = rem;
    let mut sum = (1u64 << 28) + term;

    // i = 2
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = (p1 + p2 + 1) >> 1;
    sum += term;

    // i = 3
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = ((p1 + p2 + 1) * 1_431_655_766) >> 32;
    sum += term;

    // i = 4
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = (p1 + p2 + 2) >> 2;
    sum += term;

    // i = 5
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = ((p1 + p2 + 2) * 858_993_460) >> 32;
    sum += term;

    // i = 6
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = ((p1 + p2 + 3) * 715_827_883) >> 32;
    sum += term;

    // i = 7
    let p1 = ((term >> 12) * rem + 0x8000) >> 16;
    let p2 = (((term & 0xFFF) * rem + 0x8000) >> 16) >> 12;
    term = ((p1 + p2 + 3) * 613_566_757) >> 32;
    sum += term;

    // i = 8, 9, 10: term <= 4094 < 4096 => term >> 12 == 0, p1 == 0 always.
    let p2 = (term * rem + 0x8000) >> 28;
    term = (p2 + 4) >> 3;
    sum += term;

    let p2 = (term * rem + 0x8000) >> 28;
    term = ((p2 + 4) * 477_218_589) >> 32;
    sum += term;

    let p2 = (term * rem + 0x8000) >> 28;
    term = ((p2 + 5) * 429_496_730) >> 32;
    sum += term;

    let s2 = (sum << 2) + ((1u64 << shift) >> 1);
    (s2 >> shift) as i32
}

/// Q16.16 exponential (`fix16_exp`, unrolled zero-`idiv` Taylor + fast reciprocal).
pub fn fix16_exp(in_value: Fix16) -> Fix16 {
    if in_value == 0 {
        return FIX16_ONE;
    }
    if in_value == FIX16_ONE {
        return FIX16_E;
    }
    if in_value >= 681_391 {
        return FIX16_MAXIMUM;
    }
    if in_value <= -772_243 {
        return 0;
    }
    if in_value < -fix16_from_int(10) {
        let half_in = in_value / 2;
        let pos = exp_pos_fast(half_in.unsigned_abs());
        let half = fix16_div(FIX16_ONE, pos);
        return fix16_mul_no_ovf(half, half);
    }
    let pos = exp_pos_fast(in_value.unsigned_abs());
    if in_value < 0 {
        fix16_div(FIX16_ONE, pos)
    } else {
        pos
    }
}

#[inline(always)]
const fn div_log_u64(a: i32, b_pos: i32) -> i32 {
    let den = if b_pos <= 0 { 1u64 } else { b_pos as u64 };
    let num = (a.unsigned_abs() as u64) << 17;
    let q17 = num / den;
    let res = ((q17 + 1) >> 1) as i32;
    if a < 0 { res.wrapping_neg() } else { res }
}

#[inline(always)]
const fn log_prescale(mut x: i32) -> (i32, i32) {
    let mut scaling = 0i32;
    while x > 6_553_600 {
        let q17 = ((x as u64) << 17) / 3_578_144u64;
        x = ((q17 + 1) >> 1) as i32;
        scaling += 262_144;
    }
    if x < FIX16_ONE {
        let s = (x as u32).leading_zeros() - 15;
        x <<= s;
        scaling -= (s as i32) * 45_426;
    }
    (x, scaling)
}

#[inline(always)]
const fn log_iter0(x: i32) -> (i32, bool) {
    const EXP_2: i32 = 484_249;
    let diff = x - EXP_2;
    let q = ((diff.unsigned_abs() as u64) << 17) / (EXP_2 as u64);
    let mag = ((q + 1) >> 1) as i32;
    let mut delta = if diff < 0 { -mag } else { mag };
    if delta > 196_608 {
        delta = 196_608;
    }
    (131_072 + delta, delta > 1 || delta < -1)
}

#[inline(always)]
const fn log_step(x: i32, guess: i32, count: u32) -> (i32, bool) {
    let e = if guess <= 0 {
        FIX16_ONE
    } else {
        exp_pos_fast(guess as u32)
    };
    let mut d = div_log_u64(x - e, e);
    if d > 196_608 {
        d = 196_608;
    }
    (guess + d, count < 10 && (d > 1 || d < -1))
}

/// Q16.16 natural logarithm (`fix16_log`).
pub fn fix16_log(in_value: Fix16) -> Fix16 {
    if in_value <= 0 {
        return FIX16_MINIMUM;
    }
    let (x, scaling) = log_prescale(in_value);
    let (mut guess, mut keep) = log_iter0(x);
    let mut count = 1u32;
    while keep && count < 11 {
        let (ng, nk) = log_step(x, guess, count);
        guess = ng;
        keep = nk;
        count += 1;
    }
    guess + scaling
}

/// Q16.16 base-2 logarithm (`fix16_log2`, `leading_zeros` + branchless 16-step squaring).
pub fn fix16_log2(x_in: Fix16) -> Fix16 {
    if x_in <= 0 {
        return FIX16_OVERFLOW;
    }
    let mut x = x_in as u32;
    let mut offset = 0i32;
    if x < 65_536 {
        let s = x.leading_zeros() - 15;
        x <<= s;
        offset = -((s as i32) * FIX16_ONE);
    }
    let mut result = 0i32;
    while x >= 131_072 {
        result += 1;
        x = (x >> 1) + (x & 1);
    }
    let mut xv = x as u64;
    for _ in 0..16 {
        let sq = (xv * xv + 0x8000) >> 16;
        let ge = sq >= 131_072;
        result = (result << 1) | (ge as i32);
        xv = if ge { (sq >> 1) + (sq & 1) } else { sq };
    }
    if ((xv * xv + 0x8000) >> 16) >= 131_072 {
        result += 1;
    }
    result + offset
}

/// Saturating Q16.16 base-2 logarithm (`fix16_slog2`).
#[inline]
pub fn fix16_slog2(x: Fix16) -> Fix16 {
    let retval = fix16_log2(x);
    if retval == FIX16_OVERFLOW {
        FIX16_MINIMUM
    } else {
        retval
    }
}

#[inline]
fn four_point_dft(
    input: &[u8],
    base: usize,
    stride: usize,
    real: &mut [Fix16],
    imag: &mut [Fix16],
) {
    let x0 = (input[base] as i32) << 8;
    let x1 = (input[base + stride] as i32) << 8;
    let x2 = (input[base + 2 * stride] as i32) << 8;
    let x3 = (input[base + 3 * stride] as i32) << 8;

    real[0] = x0 + x1 + x2 + x3;
    imag[0] = 0;
    real[1] = x0 - x2;
    imag[1] = -x1 + x3;
    real[2] = x0 - x1 + x2 - x3;
    imag[2] = 0;
    real[3] = x0 - x2;
    imag[3] = x1 - x3;
}

#[inline]
const fn rbit_n(x: u32, n: u32) -> usize {
    if n == 0 {
        0
    } else {
        (x << (32 - n)).reverse_bits() as usize
    }
}

#[inline]
const fn ilog2(mut x: usize) -> i32 {
    let mut result = -1;
    while x != 0 {
        x >>= 1;
        result += 1;
    }
    result
}

/// Real-input radix-2 fixed-point FFT (`fix16_fft`, default `INPUT_TYPE = uint8_t`).
///
/// `transform_length = input.len()` must be a power of two `>= 4`, and `real`/`imag`
/// must have at least `transform_length` elements.
pub fn fix16_fft(input: &[u8], real: &mut [Fix16], imag: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_fft(input, real, imag) {
        return;
    }
    let log_length = ilog2(input.len());
    if log_length < 2 {
        return;
    }
    let n = 1usize << (log_length as u32);
    assert!(real.len() >= n && imag.len() >= n);
    let real = &mut real[..n];
    let imag = &mut imag[..n];

    let quarter = n / 4;
    let rbit_bits = (log_length - 2) as u32;
    for i in 0..quarter {
        let in_idx = rbit_n(i as u32, rbit_bits);
        let out_off = 4 * i;
        four_point_dft(
            input,
            in_idx,
            quarter,
            &mut real[out_off..out_off + 4],
            &mut imag[out_off..out_off + 4],
        );
    }

    let half = n / 2;
    if half <= 512 && log_length >= 3 {
        let mut tw_c = [0i32; 512];
        let mut tw_s = [0i32; 512];
        let half_shift = (log_length - 1) as u32;
        let pi_u32 = FIX16_PI as u32;
        for ti in 0..half {
            let ang256 = ((pi_u32.wrapping_mul(ti as u32) >> half_shift) as i32) << 8;
            tw_c[ti] = fix16_sin_reduced(26_353_589 - ang256);
            tw_s[ti] = -fix16_sin_reduced(ang256);
        }

        for stage in 2..(log_length as u32) {
            let blocksize = 1usize << stage;
            let stride = blocksize * 2;
            let blockpairs = n / stride;
            let tw_step = half / blocksize;
            if tw_step == 1 {
                let (re_lo, re_hi) = real.split_at_mut(blocksize);
                let (im_lo, im_hi) = imag.split_at_mut(blocksize);
                for (((((rb, ro), ib), io), &c), &s) in re_lo
                    .iter_mut()
                    .zip(re_hi.iter_mut())
                    .zip(im_lo.iter_mut())
                    .zip(im_hi.iter_mut())
                    .zip(tw_c[..blocksize].iter())
                    .zip(tw_s[..blocksize].iter())
                {
                    let re = fix16_mul(*ro, c).wrapping_sub(fix16_mul(*io, s));
                    let im = fix16_mul(*io, c).wrapping_add(fix16_mul(*ro, s));
                    let r0 = *rb;
                    let i0 = *ib;
                    *ro = r0.wrapping_sub(re);
                    *io = i0.wrapping_sub(im);
                    *rb = r0.wrapping_add(re);
                    *ib = i0.wrapping_add(im);
                }
            } else {
                for bp in 0..blockpairs {
                    let group = bp * stride;
                    let (re_lo, re_hi) = real[group..group + stride].split_at_mut(blocksize);
                    let (im_lo, im_hi) = imag[group..group + stride].split_at_mut(blocksize);
                    for bi in 0..blocksize {
                        let c = tw_c[bi * tw_step];
                        let s = tw_s[bi * tw_step];
                        let ro = re_hi[bi];
                        let io = im_hi[bi];
                        let re = fix16_mul(ro, c).wrapping_sub(fix16_mul(io, s));
                        let im = fix16_mul(io, c).wrapping_add(fix16_mul(ro, s));
                        let r0 = re_lo[bi];
                        let i0 = im_lo[bi];
                        re_hi[bi] = r0.wrapping_sub(re);
                        im_hi[bi] = i0.wrapping_sub(im);
                        re_lo[bi] = r0.wrapping_add(re);
                        im_lo[bi] = i0.wrapping_add(im);
                    }
                }
            }
        }
    } else {
        for stage in 2..(log_length as u32) {
            let blocksize = 1usize << stage;
            let stride = blocksize * 2;
            let blockpairs = n / stride;
            for i in 0..blocksize {
                let angle = ((FIX16_PI as u32).wrapping_mul(i as u32) >> stage) as i32;
                let c = fix16_cos(angle);
                let s = -fix16_sin(angle);
                let mut base = i;
                for _ in 0..blockpairs {
                    let odd = base + blocksize;
                    let re = fix16_mul(real[odd], c).wrapping_sub(fix16_mul(imag[odd], s));
                    let im = fix16_mul(imag[odd], c).wrapping_add(fix16_mul(real[odd], s));
                    real[odd] = real[base].wrapping_sub(re);
                    imag[odd] = imag[base].wrapping_sub(im);
                    real[base] = real[base].wrapping_add(re);
                    imag[base] = imag[base].wrapping_add(im);
                    base += stride;
                }
            }
        }
    }

    let scale = ((FIX16_ONE as u32).wrapping_mul(256) / (n as u32)) as i32;
    for (r, im) in real.iter_mut().zip(imag.iter_mut()) {
        *r = fix16_mul(*r, scale);
        *im = fix16_mul(*im, scale);
    }
}

/* --- Coarse-grained slice entry points (block granularity) --- */

pub fn fix16_sadd_slice(a: &[Fix16], b: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_sadd_slice(a, b, out) {
        return;
    }
    let n = a.len().min(b.len()).min(out.len());
    for ((&x, &y), o) in a[..n].iter().zip(&b[..n]).zip(&mut out[..n]) {
        *o = fix16_sadd(x, y);
    }
}

pub fn fix16_ssub_slice(a: &[Fix16], b: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_ssub_slice(a, b, out) {
        return;
    }
    let n = a.len().min(b.len()).min(out.len());
    for ((&x, &y), o) in a[..n].iter().zip(&b[..n]).zip(&mut out[..n]) {
        *o = fix16_ssub(x, y);
    }
}

pub fn fix16_mul_slice(a: &[Fix16], b: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_mul_slice(a, b, out) {
        return;
    }
    let n = a.len().min(b.len()).min(out.len());
    for ((&x, &y), o) in a[..n].iter().zip(&b[..n]).zip(&mut out[..n]) {
        *o = fix16_mul(x, y);
    }
}

pub fn fix16_div_slice(a: &[Fix16], b: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_div_slice(a, b, out) {
        return;
    }
    let n = a.len().min(b.len()).min(out.len());
    for ((&x, &y), o) in a[..n].iter().zip(&b[..n]).zip(&mut out[..n]) {
        *o = fix16_div_f64_exact(x, y, false);
    }
}

pub fn fix16_sdiv_slice(a: &[Fix16], b: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_sdiv_slice(a, b, out) {
        return;
    }
    let n = a.len().min(b.len()).min(out.len());
    for ((&x, &y), o) in a[..n].iter().zip(&b[..n]).zip(&mut out[..n]) {
        *o = fix16_div_f64_exact(x, y, true);
    }
}

pub fn fix16_sqrt_slice(input: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_sqrt_slice(input, out) {
        return;
    }
    let n = input.len().min(out.len());
    for (&x, o) in input[..n].iter().zip(&mut out[..n]) {
        *o = fix16_sqrt(x);
    }
}

pub fn fix16_lerp16_slice(a: &[Fix16], b: &[Fix16], fract: &[u16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_lerp16_slice(a, b, fract, out) {
        return;
    }
    let n = a.len().min(b.len()).min(fract.len()).min(out.len());
    for (((&x, &y), &f), o) in a[..n]
        .iter()
        .zip(&b[..n])
        .zip(&fract[..n])
        .zip(&mut out[..n])
    {
        *o = fix16_lerp16(x, y, f);
    }
}

pub fn fix16_sin_slice(angles: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_sin_slice(angles, out) {
        return;
    }
    let n = angles.len().min(out.len());
    for (&x, o) in angles[..n].iter().zip(&mut out[..n]) {
        *o = fix16_sin(x);
    }
}

pub fn fix16_cos_slice(angles: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_cos_slice(angles, out) {
        return;
    }
    let n = angles.len().min(out.len());
    for (&x, o) in angles[..n].iter().zip(&mut out[..n]) {
        *o = fix16_cos(x);
    }
}

pub fn fix16_atan2_slice(y: &[Fix16], x: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_atan2_slice(y, x, out) {
        return;
    }
    let n = y.len().min(x.len()).min(out.len());
    for ((&vy, &vx), o) in y[..n].iter().zip(&x[..n]).zip(&mut out[..n]) {
        *o = fix16_atan2(vy, vx);
    }
}

pub fn fix16_exp_slice(input: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_exp_slice(input, out) {
        return;
    }
    let n = input.len().min(out.len());
    for (&x, o) in input[..n].iter().zip(&mut out[..n]) {
        *o = fix16_exp(x);
    }
}

pub fn fix16_log_slice(input: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_log_slice(input, out) {
        return;
    }
    let n = input.len().min(out.len());
    let mut i = 0;
    while i + 4 <= n {
        let v0 = input[i];
        let v1 = input[i + 1];
        let v2 = input[i + 2];
        let v3 = input[i + 3];

        let ok0 = v0 > 0;
        let ok1 = v1 > 0;
        let ok2 = v2 > 0;
        let ok3 = v3 > 0;

        let (x0, sc0) = if ok0 {
            log_prescale(v0)
        } else {
            (FIX16_ONE, 0)
        };
        let (x1, sc1) = if ok1 {
            log_prescale(v1)
        } else {
            (FIX16_ONE, 0)
        };
        let (x2, sc2) = if ok2 {
            log_prescale(v2)
        } else {
            (FIX16_ONE, 0)
        };
        let (x3, sc3) = if ok3 {
            log_prescale(v3)
        } else {
            (FIX16_ONE, 0)
        };

        let (mut g0, mut k0) = if ok0 { log_iter0(x0) } else { (0, false) };
        let (mut g1, mut k1) = if ok1 { log_iter0(x1) } else { (0, false) };
        let (mut g2, mut k2) = if ok2 { log_iter0(x2) } else { (0, false) };
        let (mut g3, mut k3) = if ok3 { log_iter0(x3) } else { (0, false) };

        let mut count = 1u32;
        while (k0 || k1 || k2 || k3) && count < 11 {
            if k0 {
                let (ng, nk) = log_step(x0, g0, count);
                g0 = ng;
                k0 = nk;
            }
            if k1 {
                let (ng, nk) = log_step(x1, g1, count);
                g1 = ng;
                k1 = nk;
            }
            if k2 {
                let (ng, nk) = log_step(x2, g2, count);
                g2 = ng;
                k2 = nk;
            }
            if k3 {
                let (ng, nk) = log_step(x3, g3, count);
                g3 = ng;
                k3 = nk;
            }
            count += 1;
        }

        out[i] = if ok0 { g0 + sc0 } else { FIX16_MINIMUM };
        out[i + 1] = if ok1 { g1 + sc1 } else { FIX16_MINIMUM };
        out[i + 2] = if ok2 { g2 + sc2 } else { FIX16_MINIMUM };
        out[i + 3] = if ok3 { g3 + sc3 } else { FIX16_MINIMUM };
        i += 4;
    }
    while i < n {
        out[i] = fix16_log(input[i]);
        i += 1;
    }
}

pub fn fix16_log2_slice(input: &[Fix16], out: &mut [Fix16]) {
    #[cfg(feature = "rattle")]
    if crate::rattle_bridge::try_fix16_log2_slice(input, out) {
        return;
    }
    let n = input.len().min(out.len());
    for (&x, o) in input[..n].iter().zip(&mut out[..n]) {
        *o = fix16_log2(x);
    }
}

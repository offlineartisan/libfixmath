//! C ABI bridge to proved `PetteriAimonen/libfixmath` Rattle kernels (`liblibfixmath_rattle.so`).

#[cfg(feature = "rattle")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RattleMode {
    Rust,
    Base,
    Opt,
    All,
}

#[cfg(feature = "rattle")]
#[inline]
pub fn mode() -> RattleMode {
    static MODE: OnceLock<RattleMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("LIBFIXMATH_RATTLE").as_deref() {
        Ok("rust") => RattleMode::Rust,
        Ok("base") => RattleMode::Base,
        Ok("opt") => RattleMode::Opt,
        Ok("all") | Err(_) => RattleMode::All,
        _ => RattleMode::All,
    })
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn mode() -> RattleMode {
    RattleMode::Rust
}

#[cfg(feature = "rattle")]
unsafe extern "C" {
    fn libfixmath_rattle_sadd_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_ssub_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_mul_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_lerp16_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        f_ptr: *const u16,
        f_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sqrt_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_div_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sdiv_slice_base(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sin_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_cos_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_atan2_slice_base(
        y_ptr: *const i32,
        y_len: usize,
        x_ptr: *const i32,
        x_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_exp_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_log_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_log2_slice_base(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_fft_base(
        in_ptr: *const u8,
        in_len: usize,
        re_ptr: *mut i32,
        re_len: usize,
        im_ptr: *mut i32,
        im_len: usize,
    );

    fn libfixmath_rattle_sadd_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_ssub_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_mul_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_lerp16_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        f_ptr: *const u16,
        f_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sqrt_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_div_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sdiv_slice_opt(
        a_ptr: *const i32,
        a_len: usize,
        b_ptr: *const i32,
        b_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_sin_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_cos_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_atan2_slice_opt(
        y_ptr: *const i32,
        y_len: usize,
        x_ptr: *const i32,
        x_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_exp_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_log_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_log2_slice_opt(
        in_ptr: *const i32,
        in_len: usize,
        out_ptr: *mut i32,
        out_len: usize,
        n: usize,
    );
    fn libfixmath_rattle_fft_opt(
        in_ptr: *const u8,
        in_len: usize,
        re_ptr: *mut i32,
        re_len: usize,
        im_ptr: *mut i32,
        im_len: usize,
    );
}

#[cfg(feature = "rattle")]
macro_rules! binary_dispatch {
    ($fn_name:ident, $base_sym:ident, $opt_sym:ident) => {
        #[inline]
        pub fn $fn_name(a: &[i32], b: &[i32], out: &mut [i32]) -> bool {
            let n = a.len().min(b.len()).min(out.len());
            match mode() {
                RattleMode::Rust => false,
                RattleMode::Base => {
                    unsafe {
                        $base_sym(
                            a.as_ptr(),
                            a.len(),
                            b.as_ptr(),
                            b.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            n,
                        );
                    }
                    true
                }
                RattleMode::Opt | RattleMode::All => {
                    unsafe {
                        $opt_sym(
                            a.as_ptr(),
                            a.len(),
                            b.as_ptr(),
                            b.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            n,
                        );
                    }
                    true
                }
            }
        }
    };
}

#[cfg(feature = "rattle")]
macro_rules! unary_dispatch {
    ($fn_name:ident, $base_sym:ident, $opt_sym:ident) => {
        #[inline]
        pub fn $fn_name(input: &[i32], out: &mut [i32]) -> bool {
            let n = input.len().min(out.len());
            match mode() {
                RattleMode::Rust => false,
                RattleMode::Base => {
                    unsafe {
                        $base_sym(input.as_ptr(), input.len(), out.as_mut_ptr(), out.len(), n);
                    }
                    true
                }
                RattleMode::Opt | RattleMode::All => {
                    unsafe {
                        $opt_sym(input.as_ptr(), input.len(), out.as_mut_ptr(), out.len(), n);
                    }
                    true
                }
            }
        }
    };
}

#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_sadd_slice,
    libfixmath_rattle_sadd_slice_base,
    libfixmath_rattle_sadd_slice_opt
);
#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_ssub_slice,
    libfixmath_rattle_ssub_slice_base,
    libfixmath_rattle_ssub_slice_opt
);
#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_mul_slice,
    libfixmath_rattle_mul_slice_base,
    libfixmath_rattle_mul_slice_opt
);
#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_div_slice,
    libfixmath_rattle_div_slice_base,
    libfixmath_rattle_div_slice_opt
);
#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_sdiv_slice,
    libfixmath_rattle_sdiv_slice_base,
    libfixmath_rattle_sdiv_slice_opt
);
#[cfg(feature = "rattle")]
binary_dispatch!(
    try_fix16_atan2_slice,
    libfixmath_rattle_atan2_slice_base,
    libfixmath_rattle_atan2_slice_opt
);

#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_sqrt_slice,
    libfixmath_rattle_sqrt_slice_base,
    libfixmath_rattle_sqrt_slice_opt
);
#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_sin_slice,
    libfixmath_rattle_sin_slice_base,
    libfixmath_rattle_sin_slice_opt
);
#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_cos_slice,
    libfixmath_rattle_cos_slice_base,
    libfixmath_rattle_cos_slice_opt
);
#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_exp_slice,
    libfixmath_rattle_exp_slice_base,
    libfixmath_rattle_exp_slice_opt
);
#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_log_slice,
    libfixmath_rattle_log_slice_base,
    libfixmath_rattle_log_slice_opt
);
#[cfg(feature = "rattle")]
unary_dispatch!(
    try_fix16_log2_slice,
    libfixmath_rattle_log2_slice_base,
    libfixmath_rattle_log2_slice_opt
);

#[cfg(feature = "rattle")]
#[inline]
pub fn try_fix16_lerp16_slice(a: &[i32], b: &[i32], fract: &[u16], out: &mut [i32]) -> bool {
    let n = a.len().min(b.len()).min(fract.len()).min(out.len());
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                libfixmath_rattle_lerp16_slice_base(
                    a.as_ptr(),
                    a.len(),
                    b.as_ptr(),
                    b.len(),
                    fract.as_ptr(),
                    fract.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                libfixmath_rattle_lerp16_slice_opt(
                    a.as_ptr(),
                    a.len(),
                    b.as_ptr(),
                    b.len(),
                    fract.as_ptr(),
                    fract.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    n,
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_fix16_fft(input: &[u8], real: &mut [i32], imag: &mut [i32]) -> bool {
    let n = input.len();
    if n < 4 || n > 65_536 || !n.is_power_of_two() || real.len() < n || imag.len() < n {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                libfixmath_rattle_fft_base(
                    input.as_ptr(),
                    input.len(),
                    real.as_mut_ptr(),
                    real.len(),
                    imag.as_mut_ptr(),
                    imag.len(),
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                libfixmath_rattle_fft_opt(
                    input.as_ptr(),
                    input.len(),
                    real.as_mut_ptr(),
                    real.len(),
                    imag.as_mut_ptr(),
                    imag.len(),
                );
            }
            true
        }
    }
}

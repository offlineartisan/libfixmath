# Rattle DSP Flow Ledger — `libfixmath`

- **Upstream:** `PetteriAimonen/libfixmath` (commit `eb9220c57e477e822357e28f86c909f381a5e751`), MIT
- **Target hardware:** `x86_64-linux`
- **Locked numerical contract:** **Regime A (`0 LSB` bit-exact `i32` Q16.16 parity)** across all arithmetic, saturating, sqrt/div, trig/transcendental, and `fix16_fft` kernels.

## Stage 1 — Oracle Freeze
- **Status:** `done` (delegated to [stage1+2: libfixmath (Wave 4 #51)](t3-thread://v2/1b5c15e2-c8bc-4fd4-a262-ad855a7ed409/thread:delegated-task:command%3Amcp%3A96770c81-b5c7-41b6-8bb0-f05d99b43fa3%3Adelegate-task%3A77b35758-a4c7-48bb-bdbf-a198842da421))
- **Upstream tests:** `ctest` `242/242` passed (`100%`) + `fixtest` exit `0`.
- **Build:** `gcc -O2 -fno-fast-math -DFIXMATH_NO_CACHE -Wall -Wextra` (`0` warnings).
- **Fixtures:** 13 inputs + 19 goldens (`57,344` `i32` elements / `229,376` bytes), 32/32 SHA-256 verified.

## Stage 2 — GEDK Pure-Rust Port
- **Status:** `done` (delegated to [stage1+2: libfixmath (Wave 4 #51)](t3-thread://v2/1b5c15e2-c8bc-4fd4-a262-ad855a7ed409/thread:delegated-task:command%3Amcp%3A96770c81-b5c7-41b6-8bb0-f05d99b43fa3%3Adelegate-task%3A77b35758-a4c7-48bb-bdbf-a198842da421))
- **Parity:** `8/8` tests passed (`0` warnings, `cargo fmt --check` pass), **`0 LSB` (`0` differing bytes)** across all 19/19 golden files.
- **Snapshot:** `gedk_app/orig_snapshot/dsp.rs` (`cmp -s` verified).
- **Pinned baseline (`taskset -c 0`, 51 rounds):** `arith_batch_4096 = 8.14 us`, `sqrt_div_batch_4096 = 357.85 us`, `trig_batch_4096 = 4005.96 us`, `fix16_fft_256 = 13.70 us`, `fix16_fft_1024 = 56.10 us`, `end_to_end = 3592.70 us`.

## Stage 3 — Proved Rattle Baseline
- **Status:** `done` (delegated to [rattle-dsp-flow: libfixmath (Stages 3-6, Wave 4 #51)](t3-thread://v2/1b5c15e2-c8bc-4fd4-a262-ad855a7ed409/thread:delegated-task:command%3Amcp%3A96770c81-b5c7-41b6-8bb0-f05d99b43fa3%3Adelegate-task%3Af59000f3-8959-4ca7-9e13-4f00d0729791))
- **Crates (`3` total, `#![total]`, `proved = True`, `0` axioms / `0` unproved):**
  - `//libfixmath/base:libfixmath_base`: 14 batch Q16.16 kernels + 11 mechanized `ℤ`/`ℚ` theorems (`FixmathTheorems.antt`: saturation bounds/idempotence, `lerp16` affine convexity & endpoint/symmetry identities, radix-2 & 4-point DFT Parseval energy conservation).
  - `//libfixmath:libfixmath_bridge` + `liblibfixmath_rattle.so` (`o3 = True, whole_program = True`, `-fuse-ld=bfd`, 28 `extern "C"` exports).
- **Parity:** `8/8` tests (`0 LSB` across all 19/19 goldens = `57,344` `i32`s) pass across `LIBFIXMATH_RATTLE=rust|base|opt|all`.

## Stage 4 — Proved Rattle Optimization
- **Status:** `done`
- **Crate:** `//libfixmath/opt:libfixmath_opt` — 14 AVX2 SIMD/ILP kernels (lane-exact `i32x8` `sadd`/`ssub`, `i32x4`/`vpmuldq` `mul`/`lerp16`, 4-wide `vsqrtpd`/`vdivpd` exact-verified `sqrt`/`div`/`sdiv`/`atan2`, zero-`idiv` 4-wide Barrett `sin`/`cos`/`exp`/`log`/`log2`, L1-stack-twiddle AVX2 `fix16_fft`).
- **Planted bugs (2/2 rejected & cleanly restored):** `libfixmath_base::fix16_sadd_scalar` saturation clamp off-by-1 (`exit 1`); `libfixmath_opt::sadd_i32x8` `saturating_add -> saturating_sub` (`exit 1`).
- **`objdump -d` audit:** `1,520` `%ymm`, `3,582` `%xmm`, `0` `ud2` in hot kernels (only standard `_overflow`/`_panic` runtime stubs).

## Stage 5 — Backport & 3-Way Benchmark
- **Status:** `done`
- **Bucket A backported (`gedk_app/src/dsp.rs`, `orig_snapshot/dsp.rs` untouched):** 4-wide verified `sqrt`/`div`/`atan2`, zero-`idiv` Barrett `sin`/`cos`/`exp`, Newton `log`/`log2`, and L1-twiddle `fix16_fft`.
- **Bucket B (Rattle-only gap):** `rattle_opt` leads on `arith_batch_4096` (`1.68x` over backport), `fix16_fft_256` (`1.31x`), `fix16_fft_1024` (`1.40x`), and `trig_batch_4096` due to explicit `core::simd` AVX2 `i32x8`/`i32x4`/`vpmuldq` and proof-discharged bounds-check elision (`0 ud2`).
- **Pinned 3-way benchmark (`taskset -c 0`, 15 seeded-shuffled rounds, `bench/{run.json,timings.csv}`):**
  - `arith_batch_4096`: `8.77 -> 5.05 -> 8.46 us` (**`1.74x`** Rattle, `1.04x` backport, `8.3%` cap)
  - `sqrt_div_batch_4096`: `112.36 -> 33.80 -> 27.91 us` (**`3.32x`** Rattle, **`4.03x`** backport, `107.5%` cap)
  - `trig_batch_4096`: `1400.91 -> 491.75 -> 502.02 us` (**`2.85x`** Rattle, **`2.79x`** backport, `98.9%` cap)
  - `fix16_fft_256`: `9.96 -> 4.03 -> 5.29 us` (**`2.47x`** Rattle, `1.88x` backport, `78.8%` cap)
  - `fix16_fft_1024`: `43.92 -> 18.25 -> 25.47 us` (**`2.41x`** Rattle, `1.72x` backport, `71.9%` cap)
  - `end_to_end`: `1557.62 -> 576.79 -> 551.90 us` (**`2.70x`** Rattle, **`2.82x`** backport, `102.5%` cap)

## Stage 6 — Final Check
- **Status:** `done` — `./dsp_flow/libfixmath/check` exited `0`, `0` axioms, zero-Rattle default build green, `/home/offlineartisan/.t3/projects/gedk/` untouched.

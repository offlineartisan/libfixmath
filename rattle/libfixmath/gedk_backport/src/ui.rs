//! Minimal GEDK inspection view for `libfixmath_gedk`.

use gedk::prelude::*;

use crate::dsp::{Backend, LibfixmathTelemetry, fix16_to_float};

/// Renders Q16.16 fixed-point math and FFT summary telemetry.
pub struct LibfixmathView {
    pub telemetry: LibfixmathTelemetry,
    pub backend: Backend,
}

impl LibfixmathView {
    pub fn new(telemetry: LibfixmathTelemetry, backend: Backend) -> Self {
        Self { telemetry, backend }
    }

    pub fn summary_lines(&self) -> [String; 8] {
        let t = self.telemetry;
        [
            format!("libfixmath GEDK — backend: {}", self.backend.as_str()),
            format!(
                "sin(pi/4):  {:>10} ({:.6})",
                t.sample_sin_pi_4,
                fix16_to_float(t.sample_sin_pi_4)
            ),
            format!(
                "cos(pi/4):  {:>10} ({:.6})",
                t.sample_cos_pi_4,
                fix16_to_float(t.sample_cos_pi_4)
            ),
            format!(
                "sqrt(2):    {:>10} ({:.6})",
                t.sample_sqrt_two,
                fix16_to_float(t.sample_sqrt_two)
            ),
            format!(
                "exp(1):     {:>10} ({:.6})",
                t.sample_exp_one,
                fix16_to_float(t.sample_exp_one)
            ),
            format!(
                "log(e):     {:>10} ({:.6})",
                t.sample_log_e,
                fix16_to_float(t.sample_log_e)
            ),
            format!(
                "log2(2):    {:>10} ({:.6})",
                t.sample_log2_two,
                fix16_to_float(t.sample_log2_two)
            ),
            format!(
                "FFT256 DC:  {:>10}  peak_bin={}  mag_sq={}",
                t.fft256_dc_real, t.fft256_peak_bin, t.fft256_peak_mag_sq
            ),
        ]
    }
}

impl Render for LibfixmathView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let lines = self.summary_lines();
        let mut body = div().flex().flex_col().gap(px(4.0));
        for line in &lines[1..] {
            body = body.child(line.clone());
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(16.0))
            .bg(rgb(0x16181d))
            .text_color(white())
            .child(lines[0].clone())
            .child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{FIX16_E, FIX16_ONE};

    fn assert_is_render<T: Render>() {}

    #[test]
    fn view_builds_and_formats_telemetry() {
        assert_is_render::<LibfixmathView>();
        let mut sig = [128u8; 256];
        for (i, slot) in sig.iter_mut().enumerate() {
            *slot = if (i / 8) % 2 == 0 { 220 } else { 36 };
        }
        let telemetry = LibfixmathTelemetry::from_fft256_signal(&sig);
        assert_eq!(telemetry.sample_exp_one, FIX16_E);
        assert_eq!(telemetry.sample_log2_two, FIX16_ONE);
        assert!(telemetry.fft256_peak_bin > 0);
        let view = LibfixmathView::new(telemetry, Backend::Rust);
        let lines = view.summary_lines();
        assert!(lines[0].contains("backend: rust"));
        assert!(lines[7].contains("FFT256 DC:"));
    }
}

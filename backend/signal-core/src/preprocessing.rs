use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalizationMethod {
    ZScore,
    MinMax,
    Robust,
    Max,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizationConfig {
    pub method: NormalizationMethod,
    pub clip: Option<(f64, f64)>,
    pub per_channel: bool,
}

impl Default for NormalizationConfig {
    fn default() -> Self {
        Self { method: NormalizationMethod::ZScore, clip: None, per_channel: true }
    }
}

pub fn normalize_zscore(data: &mut [f64], clip: Option<(f64, f64)>) {
    use statrs::statistics::Statistics;
    if data.is_empty() { return; }
    let mean = data.mean();
    let std = data.std_dev();
    if let (Some(mean), Some(std)) = (mean, std) {
        if std > 0.0 {
            for x in data.iter_mut() {
                let z = (*x - mean) / std;
                *x = if let Some((lo, hi)) = clip { z.clamp(lo, hi) } else { z };
            }
        }
    }
}

pub fn normalize_minmax(data: &mut [f64], target_range: Option<(f64, f64)>) {
    if data.is_empty() { return; }
    let min = data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max = data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
    let range = max - min;
    let (lo, hi) = target_range.unwrap_or((0.0, 1.0));
    if range > 0.0 {
        for x in data.iter_mut() {
            *x = lo + (*x - min) * (hi - lo) / range;
        }
    }
}

pub fn resample_linear(data: &[f64], original_sr: f64, target_sr: f64) -> Vec<f64> {
    if (target_sr - original_sr).abs() < f64::EPSILON {
        return data.to_vec();
    }
    let ratio = target_sr / original_sr;
    let new_len = (data.len() as f64 * ratio).round() as usize;
    let mut out = Vec::with_capacity(new_len);
    for i in 0..new_len {
        let pos = i as f64 / ratio;
        let idx = pos.floor() as usize;
        let frac = pos - idx as f64;
        if idx + 1 < data.len() {
            out.push(data[idx] * (1.0 - frac) + data[idx + 1] * frac);
        } else {
            out.push(*data.last().unwrap_or(&0.0));
        }
    }
    out
}

pub fn notch_filter(data: &mut [f64], freq_hz: f64, sr: f64, quality: f64) {
    let omega = 2.0 * std::f64::consts::PI * freq_hz / sr;
    let r = 1.0 - 1.0 / (2.0 * quality);
    let cos_w = omega.cos();
    let b0 = 1.0;
    let b1 = -2.0 * cos_w;
    let b2 = 1.0;
    let a0 = 1.0;
    let a1 = -2.0 * r * cos_w;
    let a2 = r * r;
    let mut x1 = 0.0;
    let mut x2 = 0.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    for x in data.iter_mut() {
        let y = (b0 * *x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0;
        x2 = x1;
        x1 = *x;
        y2 = y1;
        y1 = y;
        *x = y;
    }
}

pub fn remove_dc_offset(data: &mut [f64]) {
    let mean: f64 = data.iter().sum::<f64>() / data.len() as f64;
    for x in data.iter_mut() {
        *x -= mean;
    }
}

pub fn detrend(data: &mut [f64], order: usize) {
    let n = data.len() as f64;
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut sum_xy = 0.0;
    let mut sum_x2 = 0.0;
    for (i, y) in data.iter().enumerate() {
        let x = i as f64;
        sum_x += x;
        sum_y += y;
        sum_xy += x * y;
        sum_x2 += x * x;
    }
    let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
    let intercept = (sum_y - slope * sum_x) / n;
    for (i, y) in data.iter_mut().enumerate() {
        let trend = intercept + slope * i as f64;
        *y -= if order == 0 { trend } else { 0.0 };
    }
}

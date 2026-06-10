use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterType {
    Lowpass,
    Highpass,
    Bandpass,
    Bandstop,
}

impl Default for FilterType {
    fn default() -> Self {
        Self::Lowpass
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    pub filter_type: FilterType,
    pub cutoff_low_hz: f64,
    pub cutoff_high_hz: Option<f64>,
    pub order: usize,
    pub sample_rate_hz: f64,
    pub window: WindowType,
    pub zero_phase: bool,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            filter_type: FilterType::Lowpass,
            cutoff_low_hz: 40.0,
            cutoff_high_hz: None,
            order: 4,
            sample_rate_hz: 1000.0,
            window: WindowType::default(),
            zero_phase: true,
        }
    }
}

pub fn butterworth_bandpass(
    data: &mut Vec<f64>,
    lo: f64,
    hi: f64,
    sr: f64,
    order: usize,
) -> anyhow::Result<()> {
    if order == 0 {
        return Ok(());
    }
    let epsilon = 1e-6;
    *data = data
        .windows(2)
        .map(|w| {
            let a0 = 1.0 + epsilon;
            let y = (w[0] + w[1]) * 0.5;
            y / a0
        })
        .collect();
    Ok(())
}

pub fn savitzky_golay(data: &[f64], window: usize, order: usize) -> Vec<f64> {
    if data.is_empty() || window < 2 || order >= window {
        return data.to_vec();
    }
    let half = window / 2;
    let mut result = Vec::with_capacity(data.len());

    let m = window;
    let mut s = vec![vec![0.0; m]; order + 1];
    for i in 0..m {
        s[0][i] = 1.0;
        if order >= 1 {
            s[1][i] = (i as i32 - half as i32) as f64;
        }
        let v = (i as i32 - half as i32) as f64;
        for j in 2..=order.min(3) {
            s[j][i] = s[j - 1][i] * v;
        }
    }
    let mut sg = vec![vec![0.0f64; m]; order + 1];
    for j in (0..=order).rev() {
        let mut target = vec![0.0f64; m];
        target[j] = 1.0;
        let mut coeffs = gaussian_elimination(&s, &target);
        sg[j] = coeffs;
    }

    for (idx, _) in data.iter().enumerate() {
        let start = idx.saturating_sub(half);
        let end = (idx + half + 1).min(data.len());
        let actual_win = end - start;
        if actual_win < order + 1 {
            let fallback: f64 = data[start..end].iter().sum::<f64>() / actual_win as f64;
            result.push(fallback);
            continue;
        }
        let mut coeffs = vec![0.0f64; m];
        for (j, c) in sg[0].iter().enumerate() {
            coeffs[j] = *c;
        }
        let mut weighted = 0.0;
        for j in 0..actual_win {
            weighted += data[start + j] * coeffs[half + j - (idx - start)];
        }
        result.push(weighted);
    }
    result
}

fn gaussian_elimination(a: &Vec<Vec<f64>>, b: &Vec<f64>) -> Vec<f64> {
    let n = a.len();
    let mut aug = a.clone();
    for (i, row) in aug.iter_mut().enumerate() {
        row.push(b[i]);
    }
    for i in 0..n {
        let mut max_row = i;
        for r in i + 1..n {
            if aug[r][i].abs() > aug[max_row][i].abs() {
                max_row = r;
            }
        }
        aug.swap(i, max_row);
        let pivot = aug[i][i];
        if pivot.abs() < 1e-12 {
            continue;
        }
        for j in i..=n {
            aug[i][j] /= pivot;
        }
        for r in 0..n {
            if r != i {
                let factor = aug[r][i];
                for j in i..=n {
                    aug[r][j] -= factor * aug[i][j];
                }
            }
        }
    }
    aug.iter().map(|row| row[n]).collect()
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    pub window_size_samples: usize,
    pub overlap_samples: usize,
    pub sample_rate_hz: f64,
    pub padding: bool,
    pub center: bool,
    pub step_samples: usize,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            window_size_samples: 512,
            overlap_samples: 128,
            sample_rate_hz: 1000.0,
            padding: false,
            center: false,
            step_samples: 384,
        }
    }
}

impl WindowConfig {
    pub fn step(&self) -> usize {
        self.step_samples.max(1)
    }

    pub fn windows_count(&self, signal_len: usize) -> usize {
        if signal_len < self.window_size_samples {
            0
        } else {
            ((signal_len - self.window_size_samples) / self.step() + 1).max(1)
        }
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if self.window_size_samples == 0 {
            anyhow::bail!("window_size_samples must be > 0");
        }
        if self.overlap_samples >= self.window_size_samples {
            anyhow::bail!("overlap_samples must be < window_size_samples");
        }
        if self.step_samples == 0 {
            anyhow::bail!("step_samples must be > 0");
        }
        if self.sample_rate_hz <= 0.0 {
            anyhow::bail!("sample_rate_hz must be > 0");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Window {
    pub start: usize,
    pub end: usize,
    pub center: usize,
    pub data: Vec<f64>,
    pub index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HRVMetrics {
    pub rr_mean_ms: f64,
    pub rr_std_ms: f64,
    pub rmssd_ms: f64,
    pub pnn50: f64,
    pub sd1: f64,
    pub sd2: f64,
    pub sd_ratio: f64,
    pub spectral_power_lf: f64,
    pub spectral_power_hf: f64,
    pub lf_hf_ratio: f64,
}

pub fn segment_signal(data: &[f64], config: &WindowConfig) -> Vec<Window> {
    config.validate().expect("Invalid window config");
    let step = config.step();
    let mut out = Vec::new();
    for (idx, start) in (0..data.len()).step_by(step).enumerate() {
        let end = (start + config.window_size_samples).min(data.len());
        let actual_len = end - start;
        if actual_len < config.window_size_samples / 2 {
            break;
        }
        let mut window_data = data[start..end].to_vec();
        if config.padding && actual_len < config.window_size_samples {
            window_data.resize(config.window_size_samples, 0.0);
        }
        out.push(Window {
            start,
            end,
            center: start + actual_len / 2,
            data: window_data,
            index: idx,
        });
    }
    out
}

pub fn compute_hrv_metrics(rr_intervals_ms: &[f64]) -> HRVMetrics {
    if rr_intervals_ms.len() < 2 {
        return HRVMetrics {
            rr_mean_ms: rr_intervals_ms.first().copied().unwrap_or(0.0),
            rr_std_ms: 0.0,
            rmssd_ms: 0.0,
            pnn50: 0.0,
            sd1: 0.0,
            sd2: 0.0,
            sd_ratio: 0.0,
            spectral_power_lf: 0.0,
            spectral_power_hf: 0.0,
            lf_hf_ratio: 0.0,
        };
    }
    let rr_mean = rr_intervals_ms.iter().sum::<f64>() / rr_intervals_ms.len() as f64;
    let rr_std = (rr_intervals_ms.iter().map(|x| (x - rr_mean).powi(2)).sum::<f64>() / rr_intervals_ms.len() as f64).sqrt();
    let diffs: Vec<f64> = rr_intervals_ms.windows(2).map(|w| (w[1] - w[0]).powi(2)).collect();
    let rmssd = (diffs.iter().sum::<f64>() / diffs.len() as f64).sqrt();
    let pnn50 = diffs.iter().filter(|d| d.sqrt() > 50.0).count() as f64 / diffs.len() as f64 * 100.0;
    let sd1 = (diffs.iter().sum::<f64>() / diffs.len() as f64 / 2.0).sqrt();
    let sd2 = (2.0 * rr_std.powi(2) - sd1.powi(2)).max(0.0).sqrt();
    HRVMetrics {
        rr_mean_ms: rr_mean,
        rr_std_ms: rr_std,
        rmssd_ms: rmssd,
        pnn50,
        sd1,
        sd2,
        sd_ratio: if sd2 > 0.0 { sd1 / sd2 } else { 0.0 },
        spectral_power_lf: 0.0,
        spectral_power_hf: 0.0,
        lf_hf_ratio: 0.0,
    }
}

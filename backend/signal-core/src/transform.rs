use rustfft::{FftPlanner, num_complex::Complex};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpectrogramConfig {
    pub window_size: usize,
    pub hop_size: usize,
    pub window_type: WindowType,
    pub normalize: bool,
    pub log_scale: bool,
}

impl Default for SpectrogramConfig {
    fn default() -> Self {
        Self {
            window_size: 256,
            hop_size: 128,
            window_type: WindowType::Hann,
            normalize: true,
            log_scale: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowType {
    Rectangular,
    Hamming,
    Hann,
    Blackman,
}

impl Default for WindowType {
    fn default() -> Self {
        Self::Hann
    }
}

impl WindowType {
    fn coefs(&self, n: usize) -> Vec<f64> {
        match self {
            Self::Rectangular => vec![1.0; n],
            Self::Hamming => (0..n).map(|i| 0.54 - 0.46 * (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()).collect(),
            Self::Hann => (0..n).map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos())).collect(),
            Self::Blackman => (0..n).map(|i| 0.42 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos() + 0.08 * (4.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spectrogram {
    pub freqs: Vec<f64>,
    pub times: Vec<f64>,
    pub magnitudes: Vec<Vec<f64>>,
    pub sample_rate: f64,
    pub config: SpectrogramConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerSpectrum {
    pub freqs: Vec<f64>,
    pub magnitudes: Vec<f64>,
    pub phase: Vec<f64>,
    pub sample_rate: f64,
}

pub fn compute_fft(data: &[f64], sr: f64) -> (Vec<f64>, Vec<f64>) {
    let n = data.len().next_power_of_two();
    let mut buf = vec![Complex { re: 0.0, im: 0.0 }; n];
    for (i, v) in data.iter().enumerate() {
        buf[i] = Complex { re: *v, im: 0.0 };
    }
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut buf);
    let mags: Vec<f64> = buf.iter().map(|c| (c.re * c.re + c.im * c.im).sqrt() / n as f64).collect();
    let freqs: Vec<f64> = (0..n).map(|i| i as f64 * sr / n as f64).collect();
    (freqs, mags)
}

pub fn compute_ifft(freq_data: &[Complex<f64>]) -> Vec<f64> {
    let n = freq_data.len();
    let mut buf = freq_data.to_vec();
    let mut planner = FftPlanner::new();
    let ifft = planner.plan_fft_inverse(n);
    ifft.process(&mut buf);
    buf.iter().map(|c| c.re / n as f64).collect()
}

pub fn power_spectrum(data: &[f64], sr: f64) -> PowerSpectrum {
    let (freqs, mags) = compute_fft(data, sr);
    let n = mags.len();
    let half = n / 2;
    let freqs_half = freqs[..half].to_vec();
    let mags_half = mags[..half].to_vec();
    let phase: Vec<f64> = (0..half).map(|i| 0.0).collect();
    PowerSpectrum { freqs: freqs_half, magnitudes: mags_half, phase, sample_rate: sr }
}

pub fn spectrogram(data: &[f64], sr: f64, config: &SpectrogramConfig) -> Spectrogram {
    let window = config.window_type.coefs(config.window_size);
    let mut times = Vec::new();
    let mut columns = Vec::new();
    let mut max_mag = 0.0f64;
    for start in (0..data.len()).step_by(config.hop_size) {
        if start + config.window_size > data.len() { break; }
        let segment = &data[start..start + config.window_size];
        let mut buf: Vec<Complex<f64>> = segment.iter().zip(window.iter()).map(|(s, w)| Complex { re: s * w, im: 0.0 }).collect();
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(config.window_size);
        fft.process(&mut buf);
        let half = config.window_size / 2;
        let mags: Vec<f64> = buf[..half].iter().map(|c| (c.re * c.re + c.im * c.im).sqrt()).collect();
        max_mag = max_mag.max(mags.iter().copied().fold(0.0, f64::max));
        columns.push(mags);
        times.push(start as f64 / sr);
    }
    if config.normalize && max_mag > 0.0 {
        for col in columns.iter_mut() {
            for v in col.iter_mut() {
                *v /= max_mag;
                if config.log_scale {
                    *v = 10.0 * v.log10().max(-100.0);
                }
            }
        }
    }
    let freqs: Vec<f64> = (0..config.window_size / 2).map(|i| i as f64 * sr / config.window_size as f64).collect();
    Spectrogram { freqs, times, magnitudes: columns, sample_rate: sr, config: config.clone() }
}

pub fn cross_spectral_density(x: &[f64], y: &[f64], sr: f64) -> Vec<f64> {
    let (fx, _) = compute_fft(x, sr);
    let (fy, _) = compute_fft(y, sr);
    let half = fx.len() / 2;
    let csd: Vec<f64> = (0..half).map(|i| fx[i] * fy[i]).collect();
    csd
}

pub fn coherence(x: &[f64], y: &[f64], sr: f64) -> (Vec<f64>, Vec<f64>) {
    let (freqs, _) = compute_fft(x, sr);
    let ps_x = power_spectrum(x, sr).magnitudes;
    let ps_y = power_spectrum(y, sr).magnitudes;
    let csd = cross_spectral_density(x, y, sr);
    let half = freqs.len() / 2;
    let coh: Vec<f64> = (0..half).map(|i| {
        let num = csd[i].powi(2);
        let den = ps_x[i] * ps_y[i];
        if den > 0.0 { num / den } else { 0.0 }
    }).collect();
    (freqs[..half].to_vec(), coh)
}

pub struct WelchPSD {
    pub freqs: Vec<f64>,
    pub psd: Vec<f64>,
    pub f_res: f64,
}

use serde::{Deserialize, Serialize};
use statrs::statistics::Statistics;
use ndarray::{Array1, Array2};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeFeatures {
    pub mean: f64,
    pub median: f64,
    pub std: f64,
    pub var: f64,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub rms: f64,
    pub energy: f64,
    pub zcr: usize,
    pub kurtosis: f64,
    pub skewness: f64,
    pub entropy: f64,
    pub peak_to_peak: f64,
    pub crest_factor: f64,
    pub shape_factor: f64,
    pub impulse_factor: f64,
    pub clearance_factor: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreqFeatures {
    pub spectral_centroid: f64,
    pub spectral_bandwidth: f64,
    pub spectral_rolloff: f64,
    pub spectral_flatness: f64,
    pub spectral_flux: f64,
    pub dominant_freq: f64,
    pub power_bands: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSet {
    pub id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub signal_id: String,
    pub window_start: usize,
    pub window_end: usize,
    pub sample_rate_hz: f64,
    pub time: TimeFeatures,
    pub freq: FreqFeatures,
    pub embeddings: Option<Vec<f64>>,
    pub meta: serde_json::Value,
}

impl FeatureSet {
    pub fn new(
        signal_id: String,
        window_start: usize,
        window_end: usize,
        sample_rate_hz: f64,
        signal: &[f64],
    ) -> Self {
        let time = Self::compute_time_features(signal);
        let freq = Self::compute_freq_features(signal, sample_rate_hz);
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now(),
            signal_id,
            window_start,
            window_end,
            sample_rate_hz,
            time,
            freq,
            embeddings: None,
            meta: serde_json::Value::Null,
        }
    }

    fn compute_time_features(data: &[f64]) -> TimeFeatures {
        use statrs::statistics::Statistics;
        let mean = data.mean().unwrap_or(0.0);
        let median = Self::median(data);
        let std = data.std_dev().unwrap_or(0.0);
        let var = std * std;
        let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = max - min;
        let rms = (data.iter().map(|x| x * x).sum::<f64>() / data.len() as f64).sqrt();
        let energy = data.iter().map(|x| x * x).sum();
        let zcr = data.windows(2).filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0)).count();
        let kurtosis = Self::kurtosis(data, mean, std);
        let skewness = Self::skewness(data, mean, std);
        let entropy = Self::entropy(data);
        let peak_to_peak = max - min;
        let crest_factor = if rms > 0.0 { max / rms } else { 0.0 };
        let shape_factor = if mean.abs() > 0.0 { rms / mean.abs() } else { 0.0 };
        let impulse_factor = if rms > 0.0 { max / rms } else { 0.0 };
        let clearance_factor = if min.abs() > 0.0 { (max / min.abs()).max(0.0) } else { 0.0 };

        TimeFeatures {
            mean,
            median,
            std,
            var,
            min,
            max,
            range,
            rms,
            energy,
            zcr,
            kurtosis,
            skewness,
            entropy,
            peak_to_peak,
            crest_factor,
            shape_factor,
            impulse_factor,
            clearance_factor,
        }
    }

    fn compute_freq_features(data: &[f64], sr: f64) -> FreqFeatures {
        let n = data.len().next_power_of_two();
        let mut buf = vec![rustfft::num_complex::Complex { re: 0.0, im: 0.0 }; n];
        for (i, v) in data.iter().enumerate() {
            buf[i] = rustfft::num_complex::Complex { re: *v, im: 0.0 };
        }
        let mut planner = rustfft::FftPlanner::new();
        let fft = planner.plan_fft_forward(n);
        fft.process(&mut buf);
        let mags: Vec<f64> = buf.iter().map(|c| (c.re * c.re + c.im * c.im).sqrt()).collect();
        let freqs: Vec<f64> = (0..n).map(|i| i as f64 * sr / n as f64).collect();
        let half = n / 2;
        let freqs_half = &freqs[..half];
        let mags_half = &mags[..half];
        let total_energy: f64 = mags_half.iter().sum();
        let weighted_sum: f64 = freqs_half.iter().zip(mags_half.iter()).map(|(f, m)| f * m).sum();
        let spectral_centroid = if total_energy > 0.0 { weighted_sum / total_energy } else { 0.0 };
        let mut bw_sum = 0.0;
        for (f, m) in freqs_half.iter().zip(mags_half.iter()) {
            bw_sum += m * (f - spectral_centroid).powi(2);
        }
        let spectral_bandwidth = (bw_sum / total_energy).sqrt();

        let mut acc = 0.0;
        let mut spectral_rolloff = 0.0;
        for (f, m) in freqs_half.iter().zip(mags_half.iter()) {
            acc += m;
            if acc >= total_energy * 0.85 {
                spectral_rolloff = *f;
                break;
            }
        }

        let flatness = if mags_half.iter().all(|m| *m == 0.0) {
            0.0
        } else {
            let geometric = mags_half.iter().fold(0.0, |acc, &x| acc + x.ln());
            let geometric_mean = (geometric / mags_half.len() as f64).exp();
            let arithmetic_mean = mags_half.iter().sum::<f64>() / mags_half.len() as f64;
            if arithmetic_mean > 0.0 { geometric_mean / arithmetic_mean } else { 0.0 }
        };

        let spectral_flux = if mags_half.len() >= 2 {
            mags_half.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (mags_half.len() - 1) as f64
        } else {
            0.0
        };

        let dominant_idx = mags_half.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap_or(0);
        let dominant_freq = freqs_half.get(dominant_idx).copied().unwrap_or(0.0);

        let bands = vec![
            ("delta".to_string(), band_energy(freqs_half, mags_half, 0.5, 4.0, total_energy)),
            ("theta".to_string(), band_energy(freqs_half, mags_half, 4.0, 8.0, total_energy)),
            ("alpha".to_string(), band_energy(freqs_half, mags_half, 8.0, 13.0, total_energy)),
            ("beta".to_string(), band_energy(freqs_half, mags_half, 13.0, 30.0, total_energy)),
            ("gamma".to_string(), band_energy(freqs_half, mags_half, 30.0, 80.0, total_energy)),
            ("high-gamma".to_string(), band_energy(freqs_half, mags_half, 80.0, 200.0, total_energy)),
        ];

        FreqFeatures {
            spectral_centroid,
            spectral_bandwidth,
            spectral_rolloff,
            spectral_flatness,
            spectral_flux,
            dominant_freq,
            power_bands: bands,
        }
    }

    fn median(data: &[f64]) -> f64 {
        let mut sorted = data.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mid = sorted.len() / 2;
        if sorted.len() % 2 == 0 {
            (sorted[mid - 1] + sorted[mid]) / 2.0
        } else {
            sorted[mid]
        }
    }

    fn kurtosis(data: &[f64], mean: f64, std: f64) -> f64 {
        if std == 0.0 {
            return 0.0;
        }
        let n = data.len() as f64;
        let k = data.iter().map(|x| ((x - mean) / std).powi(4)).sum::<f64>() / n;
        k - 3.0
    }

    fn skewness(data: &[f64], mean: f64, std: f64) -> f64 {
        if std == 0.0 {
            return 0.0;
        }
        let n = data.len() as f64;
        data.iter().map(|x| ((x - mean) / std).powi(3)).sum::<f64>() / n
    }

    fn entropy(data: &[f64]) -> f64 {
        let mut histogram = std::collections::HashMap::new();
        let bin_count = 20;
        let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        if (max - min).abs() < 1e-12 {
            return 0.0;
        }
        for v in data {
            let bin = ((v - min) / (max - min) * (bin_count - 1) as f64).floor() as usize;
            *histogram.entry(bin.min(bin_count - 1)).or_insert(0.0) += 1.0;
        }
        let total: f64 = histogram.values().sum();
        histogram.values().fold(0.0, |acc, &c| {
            let p = c / total;
            if p > 0.0 { acc - p * p.ln() } else { acc }
        })
    }
}

fn band_energy(freqs: &[f64], mags: &[f64], lo: f64, hi: f64, total: f64) -> f64 {
    mags.iter()
        .zip(freqs.iter())
        .filter(|(_, f)| **f >= lo && **f <= hi)
        .map(|(m, _)| *m)
        .sum::<f64>()
        / total
}

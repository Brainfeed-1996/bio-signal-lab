use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionConfig {
    pub method: DetectionMethod,
    pub threshold: f64,
    pub adaptive: bool,
    pub window_size: usize,
    pub min_distance: usize,
    pub polarity: Polarity,
    pub refractory_ms: Option<f64>,
    pub sample_rate_hz: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectionMethod {
    FixedThreshold,
    AdaptiveMean,
    AdaptiveMedian,
    StdThreshold,
    Template,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Polarity {
    Positive,
    Negative,
    Both,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            method: DetectionMethod::AdaptiveMean,
            threshold: 3.0,
            adaptive: true,
            window_size: 100,
            min_distance: 50,
            polarity: Polarity::Both,
            refractory_ms: None,
            sample_rate_hz: 1000.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub index: usize,
    pub time_ms: f64,
    pub amplitude: f64,
    pub width_samples: usize,
    pub promoted: bool,
}

pub fn adaptive_threshold(data: &[f64], config: &DetectionConfig) -> Vec<f64> {
    let mut thresholds = Vec::with_capacity(data.len());
    let half = config.window_size / 2;
    for (i, _) in data.iter().enumerate() {
        let start = i.saturating_sub(half);
        let end = (i + half).min(data.len());
        let window = &data[start..end];
        let thresh = match config.method {
            DetectionMethod::FixedThreshold => config.threshold,
            DetectionMethod::AdaptiveMean => {
                let mean = window.iter().sum::<f64>() / window.len() as f64;
                mean + config.threshold * (window.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / window.len() as f64).sqrt()
            }
            DetectionMethod::AdaptiveMedian => {
                let mut sorted = window.to_vec();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let median = sorted[sorted.len() / 2];
                let mad = sorted.iter().map(|x| (x - median).abs()).sum::<f64>() / sorted.len() as f64;
                median + config.threshold * mad * 1.4826
            }
            DetectionMethod::StdThreshold => {
                let mean = window.iter().sum::<f64>() / window.len() as f64;
                let std = (window.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / window.len() as f64).sqrt();
                mean + config.threshold * std
            }
            DetectionMethod::Template => config.threshold,
        };
        thresholds.push(thresh);
    }
    thresholds
}

pub fn detect_peaks(data: &[f64], thresholds: &[f64], config: &DetectionConfig) -> Vec<Detection> {
    let mut detections = Vec::new();
    let mut last_idx = 0usize;
    let refractory_samples = config.refractory_ms.map(|ms| (ms * config.sample_rate_hz / 1000.0).ceil() as usize).unwrap_or(0);

    for (i, (&val, &thresh)) in data.iter().zip(thresholds.iter()).enumerate() {
        if i <= last_idx { continue; }
        let passes = match config.polarity {
            Polarity::Positive => val > thresh,
            Polarity::Negative => val < -thresh,
            Polarity::Both => val.abs() > thresh.abs(),
        };
        if passes && i >= last_idx + refractory_samples {
            let mut peak_idx = i;
            let mut peak_amp = val;
            for j in (i + 1)..(i + config.min_distance).min(data.len()) {
                if data[j].abs() > peak_amp.abs() {
                    peak_idx = j;
                    peak_amp = data[j];
                }
            }
            let mut width = 1;
            let mut k = peak_idx;
            while k > 0 && data[k].abs() > thresh.abs() * 0.5 {
                width += 1;
                k -= 1;
            }
            detections.push(Detection {
                index: peak_idx,
                time_ms: peak_idx as f64 * 1000.0 / config.sample_rate_hz,
                amplitude: peak_amp,
                width_samples: width,
                promoted: true,
            });
            last_idx = peak_idx + refractory_samples.max(config.min_distance);
        }
    }
    detections
}

pub fn on_off_detection(data: &[f64], config: &DetectionConfig) -> Vec<(usize, usize)> {
    let thresholds = adaptive_threshold(data, config);
    let mut segments = Vec::new();
    let mut on = None;
    for (i, (&val, &thresh)) in data.iter().zip(thresholds.iter()).enumerate() {
        match config.polarity {
            Polarity::Positive => {
                if val > thresh && on.is_none() { on = Some(i); }
                if val <= thresh && on.is_some() { segments.push((on.unwrap(), i)); on = None; }
            }
            Polarity::Negative => {
                if val < -thresh && on.is_none() { on = Some(i); }
                if val >= -thresh && on.is_some() { segments.push((on.unwrap(), i)); on = None; }
            }
            Polarity::Both => {
                if val.abs() > thresh.abs() && on.is_none() { on = Some(i); }
                if val.abs() <= thresh.abs() && on.is_some() { segments.push((on.unwrap(), i)); on = None; }
            }
        }
    }
    if let Some(start) = on {
        segments.push((start, data.len()));
    }
    segments
}

pub fn template_match(data: &[f64], template: &[f64], threshold: f64) -> Vec<Detection> {
    let mut detections = Vec::new();
    let t_len = template.len();
    if t_len == 0 || data.len() < t_len { return detections; }
    let t_mean = template.iter().sum::<f64>() / t_len as f64;
    let t_norm: f64 = template.iter().map(|x| (x - t_mean).powi(2)).sum::<f64>().sqrt();
    if t_norm == 0.0 { return detections; }
    for i in 0..=data.len() - t_len {
        let window = &data[i..i + t_len];
        let w_mean = window.iter().sum::<f64>() / t_len as f64;
        let mut dot = 0.0;
        let mut w_norm = 0.0;
        for (a, b) in window.iter().zip(template.iter()) {
            dot += (a - w_mean) * (b - t_mean);
            w_norm += (a - w_mean).powi(2);
        }
        let coeff = if w_norm > 0.0 { dot / (w_norm.sqrt() * t_norm) } else { 0.0 };
        if coeff > threshold {
            detections.push(Detection { index: i, time_ms: i as f64, amplitude: coeff, width_samples: t_len, promoted: false });
        }
    }
    detections
}

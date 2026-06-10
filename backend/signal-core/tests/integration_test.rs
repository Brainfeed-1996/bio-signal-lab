use signal_core::filters::savitzky_golay;
use signal_core::features::FeatureSet;
use signal_core::preprocessing::{normalize_zscore, normalize_minmax, notch_filter, resample_linear};
use signal_core::segmentation::{segment_signal, WindowConfig};
use signal_core::transform::{compute_fft, power_spectrum, spectrogram};
use signal_core::event_detection::{adaptive_threshold, detect_peaks, on_off_detection, DetectionConfig};

const SAMPLE_RATE: f64 = 1000.0;

fn make_sine(freq: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| (2.0 * std::f64::consts::PI * freq * i as f64 / SAMPLE_RATE).sin()).collect()
}

fn make_noisy_sine(freq: f64, n: usize, noise: f64) -> Vec<f64> {
    make_sine(freq, n).into_iter().map(|x| x + noise * (rand::random::<f64>() - 0.5)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_savgol_denoise() {
        let data = make_noisy_sine(10.0, 256, 0.3);
        let smoothed = savitzky_golay(&data, 11, 3);
        assert_eq!(smoothed.len(), data.len());
        let original_mean: f64 = data.iter().map(|x| x.abs()).sum::<f64>() / data.len() as f64;
        let smoothed_mean: f64 = smoothed.iter().map(|x| (x - data.iter().zip(smoothed.iter()).map(|(a,b)| a-b).sum::<f64>() / data.len() as f64).abs()).sum::<f64>() / smoothed.len() as f64;
        assert!(smoothed_mean < original_mean * 1.5);
    }

    #[test]
    fn test_notch_50hz_suppression() {
        let mut data = make_sine(50.0, 512);
        data.iter_mut().for_each(|x| *x += 0.5 * make_sine(120.0, 512)[data.iter().position(|_| true).unwrap_or(0)]);
        notch_filter(&mut data, 50.0, SAMPLE_RATE, 30.0);
        let power_after: f64 = data.iter().map(|x| x * x).sum::<f64>();
        assert!(power_after < 10.0, "50 Hz power should be reduced after notch filtering");
    }

    #[test]
    fn test_resample_quality() {
        let data: Vec<f64> = (0..500).map(|i| (i as f64 / 50.0).sin()).collect();
        let resampled_low = resample_linear(&data, 1000.0, 500.0);
        let resampled_high = resample_linear(&resampled_low, 500.0, 1000.0);
        let error: f64 = data.iter().zip(resampled_high.iter()).map(|(a, b)| (a - b).abs()).sum::<f64>() / data.len() as f64;
        assert!(error < 0.05, "Resampling error should be small, got {}", error);
    }

    #[test]
    fn test_normalize_zscore() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        normalize_zscore(&mut data, None);
        let mean = data.iter().sum::<f64>() / data.len() as f64;
        assert!(mean.abs() < 1e-10, "Mean should be ~0, got {}", mean);
    }

    #[test]
    fn test_normalize_minmax() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        normalize_minmax(&mut data, Some((0.0, 1.0)));
        assert!((data[0] - 0.0).abs() < 1e-10);
        assert!((data[4] - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_fft_peak_detection() {
        let data = make_sine(25.0, 1024);
        let (freqs, mags) = compute_fft(&data, SAMPLE_RATE);
        let peak_idx = mags.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap();
        let peak_freq = freqs[peak_idx];
        assert!((peak_freq - 25.0).abs() < 1.0, "FFT peak at ~25Hz, found {}", peak_freq);
    }

    #[test]
    fn test_feature_extraction() {
        let data = make_noisy_sine(10.0, 512, 0.1);
        let features = FeatureSet::new("test".into(), 0, data.len(), SAMPLE_RATE, &data);
        assert!(features.time.mean.abs() < 0.1, "Mean of sine should be near 0");
        assert!(features.time.entropy > 0.0, "Entropy should be > 0");
        assert!(features.freq.dominant_freq > 5.0 && features.freq.dominant_freq < 15.0, "Dominant freq should be ~10Hz");
    }

    #[test]
    fn test_segmentation_overlap() {
        let data: Vec<f64> = (0..1000).map(|i| (i as f64 / 100.0).sin()).collect();
        let cfg = WindowConfig {
            window_size_samples: 256,
            overlap_samples: 128,
            sample_rate_hz: SAMPLE_RATE,
            padding: false,
            center: false,
            step_samples: 128,
        };
        let windows = segment_signal(&data, &cfg);
        assert!(windows.len() > 5, "Should produce multiple windows");
        assert_eq!(windows[0].data.len(), 256);
    }

    #[test]
    fn test_peak_detection() {
        let mut data = vec![0.0; 100];
        data[50] = 5.0;
        data[52] = 5.0;
        let cfg = DetectionConfig::default();
        let thresholds = adaptive_threshold(&data, &cfg);
        let peaks = detect_peaks(&data, &thresholds, &cfg);
        assert!(!peaks.is_empty(), "Should detect peaks");
    }

    #[test]
    fn test_on_off_detection() {
        let mut data = vec![0.1; 50];
        data.extend_from_slice(&[5.0; 20]);
        data.extend_from_slice(&[0.1; 50]);
        let cfg = DetectionConfig {
            method: signal_core::event_detection::DetectionMethod::FixedThreshold,
            threshold: 1.0,
            ..Default::default()
        };
        let segments = on_off_detection(&data, &cfg);
        assert_eq!(segments.len(), 1, "Should find one active segment");
    }
}

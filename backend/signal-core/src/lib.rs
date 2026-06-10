pub mod filters;
pub mod features;
pub mod preprocessing;
pub mod segmentation;
pub mod transform;
pub mod event_detection;
pub mod io;

pub use filters::{butterworth_bandpass, savitzky_golay, FilterConfig, FilterType};
pub use features::{FeatureSet, TimeFeatures, FreqFeatures};
pub use preprocessing::{normalize_zscore, normalize_minmax, resample_linear, notch_filter};
pub use segmentation::{segment_signal, WindowConfig, HRVMetrics};
pub use transform::{compute_fft, spectrogram, power_spectrum, WelchPSD, WindowType};
pub use event_detection::{adaptive_threshold, detect_peaks, on_off_detection, DetectionConfig, Detection};
pub use io::{load_csv_signal, SignalMetadata};

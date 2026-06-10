use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use numpy::{PyArray1, PyArray2};
use std::collections::HashMap;

#[pyo3::pymodule]
mod pyo3_signal {
    use super::*;

    #[derive(Debug, Clone)]
    #[pyclass]
    pub struct PySignalProcessor {
        sample_rate: f64,
        data: Vec<f64>,
    }

    #[pymethods]
    impl PySignalProcessor {
        #[new]
        pub fn new(sample_rate: f64, data: Vec<f64>) -> Self {
            Self { sample_rate, data }
        }

        pub fn butterworth_lowpass(&self, cutoff: f64, order: usize) -> PyResult<Vec<f64>> {
            let mut arr = self.data.clone();
            crate::signal_core::filters::butterworth_bandpass(&mut arr, 0.0, cutoff, self.sample_rate, order)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(format!("Filter failed: {}", e)))?;
            Ok(arr)
        }

        pub fn compute_fft(&self) -> PyResult<(Vec<f64>, Vec<f64>)> {
            let (freqs, mags) = crate::signal_core::transform::compute_fft(&self.data, self.sample_rate);
            Ok((freqs, mags))
        }

        pub fn extract_features(&self) -> PyResult<Py<PyDict>> {
            let features = crate::signal_core::features::FeatureSet::new(
                "python".into(),
                0,
                self.data.len(),
                self.sample_rate,
                &self.data,
            );
            let dict = PyDict::new_bound_to_bound(self.py());
            dict.set_item("mean", features.time.mean)?;
            dict.set_item("std", features.time.std)?;
            dict.set_item("rms", features.time.rms)?;
            dict.set_item("entropy", features.time.entropy)?;
            dict.set_item("spectral_centroid", features.freq.spectral_centroid)?;
            dict.set_item("dominant_freq", features.freq.dominant_freq)?;
            Ok(dict.into())
        }

        pub fn window_statistics(&self, window_size: usize, overlap: f64) -> Py<PyList> {
            let cfg = crate::signal_core::segmentation::WindowConfig {
                window_size_samples: window_size,
                overlap_samples: (window_size as f64 * overlap).ceil() as usize,
                sample_rate_hz: self.sample_rate,
                padding: false,
                center: false,
                step_samples: 0,
            };
            let windows = crate::signal_core::segmentation::segment_signal(&self.data, &cfg);
            let list = PyList::empty_bound_to_bound(self.py());
            for w in windows {
                let dict = PyDict::new_bound_to_bound(self.py());
                dict.set_item("start", w.start).unwrap();
                dict.set_item("end", w.end).unwrap();
                dict.set_item("mean", w.data.iter().sum::<f64>() / w.data.len() as f64).unwrap();
                list.append(dict).unwrap();
            }
            list.into()
        }

        pub fn bandpower(&self, low_hz: f64, high_hz: f64) -> PyResult<f64> {
            use rustfft::{FftPlanner, num_complex::Complex};
            let n = self.data.len().next_power_of_two();
            let mut buf = vec![Complex { re: 0.0, im: 0.0 }; n];
            for (i, &v) in self.data.iter().enumerate() {
                buf[i] = Complex { re: v, im: 0.0 };
            }
            let mut planner = FftPlanner::new();
            let fft = planner.plan_fft_forward(n);
            fft.process(&mut buf);
            let mags: Vec<f64> = buf.iter().map(|c| (c.re * c.re + c.im * c.im).sqrt()).collect();
            let bin_hz = self.sample_rate / n as f64;
            let lo = (low_hz / bin_hz).floor() as usize;
            let hi = (high_hz / bin_hz).ceil() as usize;
            let power: f64 = mags.iter().skip(lo).take(hi - lo + 1).sum();
            Ok(power)
        }
    }

    #[derive(Debug, Clone)]
    #[pyclass]
    pub struct PyWaveletTransform {
        sample_rate: f64,
    }

    #[pymethods]
    impl PyWaveletTransform {
        #[new]
        pub fn new(sample_rate: f64) -> Self {
            Self { sample_rate }
        }

        pub fn cwt(&self, signal: Vec<f64>, _scales: Vec<usize>) -> PyResult<Vec<Vec<f64>>> {
            let n = signal.len();
            let mut result = vec![vec![0.0; n]; _scales.len()];
            for (scale_idx, &scale) in _scales.iter().enumerate() {
                let sigma = scale as f64 / 6.0;
                for (i, _) in signal.iter().enumerate() {
                    let mut sum = 0.0;
                    for j in 0..n {
                        let diff = (i as f64 - j as f64) / (scale as f64);
                        let w = (-diff * diff / 2.0).exp();
                        sum += signal[j] * w;
                    }
                    result[scale_idx][i] = sum / (scale as f64).sqrt();
                }
            }
            Ok(result)
        }
    }

    #[pymethods]
    #[derive(Debug)]
    pub struct Pipeline {
        steps: Vec<String>,
    }
}

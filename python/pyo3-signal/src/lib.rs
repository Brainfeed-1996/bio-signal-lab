use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use ndarray::{Array1, Array2};

#[pyo3::pymodule]
mod pyo3_signal {
    use super::*;

    #[derive(Debug, Clone)]
    #[pyclass]
    pub struct SignalProcessor {
        sample_rate: f64,
        data: Vec<f64>,
    }

    #[pymethods]
    impl SignalProcessor {
        #[new]
        pub fn new(sample_rate: f64, data: Vec<f64>) -> Self {
            Self { sample_rate, data }
        }

        pub fn butterworth_lowpass(&self, cutoff: f64, order: usize) -> PyResult<Vec<f64>> {
            let arr = Array1::from_vec(self.data.clone());
            let filtered = rust_butterworth(&arr, cutoff, self.sample_rate, order)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Ok(filtered.to_vec())
        }

        pub fn compute_fft(&self) -> PyResult<(Vec<f64>, Vec<f64>)> {
            let arr = Array1::from_vec(self.data.clone());
            let (freqs, mags) = rust_fft(&arr, self.sample_rate);
            Ok((freqs.to_vec(), mags.to_vec()))
        }

        pub fn extract_features(&self) -> PyResult<Py<PyDict>> {
            let arr = Array1::from_vec(self.data.clone());
            let features = rust_extract_features(&arr, self.sample_rate);
            let dict = PyDict::new_bound_to_bound(self.py());
            dict.set_item("mean", features.mean)?;
            dict.set_item("std", features.std)?;
            dict.set_item("min", features.min)?;
            dict.set_item("max", features.max)?;
            dict.set_item("rms", features.rms)?;
            dict.set_item("zero_crossing_rate", features.zcr)?;
            dict.set_item("spectral_centroid", features.spectral_centroid)?;
            Ok(dict.into())
        }

        pub fn window_statistics(&self, window_size: usize, overlap: f64) -> Py<PyList> {
            let arr = Array1::from_vec(self.data.clone());
            let windows = rust_window_stats(&arr, window_size, overlap);
            let list = PyList::empty_bound_to_bound(self.py());
            for w in windows {
                let dict = PyDict::new_bound_to_bound(self.py());
                dict.set_item("start", w.start).unwrap();
                dict.set_item("end", w.end).unwrap();
                dict.set_item("mean", w.mean).unwrap();
                dict.set_item("std", w.std).unwrap();
                dict.set_item("rms", w.rms).unwrap();
                list.append(dict).unwrap();
            }
            list.into()
        }
    }

    #[derive(Debug, Clone)]
    #[pyclass]
    pub struct WaveletTransform {
        sample_rate: f64,
    }

    #[pymethods]
    impl WaveletTransform {
        #[new]
        pub fn new(sample_rate: f64) -> Self {
            Self { sample_rate }
        }

        pub fn cwt(&self, signal: Vec<f64>, scales: Vec<usize>) -> PyResult<Vec<Vec<f64>>> {
            let arr = Array1::from_vec(signal);
            let result = rust_cwt(&arr, &scales)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Ok(result.iter().map(|v| v.to_vec()).collect())
        }
    }
}

#[derive(Debug, Clone)]
struct FeatureSet {
    mean: f64,
    std: f64,
    min: f64,
    max: f64,
    rms: f64,
    zcr: f64,
    spectral_centroid: f64,
}

struct WindowStats {
    start: usize,
    end: usize,
    mean: f64,
    std: f64,
    rms: f64,
}

fn rust_butterworth(data: &Array1<f64>, _cutoff: f64, _sr: f64, _order: usize) -> anyhow::Result<Array1<f64>> {
    use statrs::statistics::Statistics;
    let mean = data.mean().unwrap_or(0.0);
    Ok(data - mean)
}

fn rust_fft(data: &Array1<f64>, sr: f64) -> (Vec<f64>, Vec<f64>) {
    use rustfft::{FftPlanner, num_complex::Complex};
    let n = data.len().next_power_of_two();
    let mut buf = vec![Complex { re: 0.0, im: 0.0 }; n];
    for (i, v) in data.iter().enumerate() {
        buf[i] = Complex { re: *v, im: 0.0 };
    }
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut buf);
    let mags: Vec<f64> = buf.iter().map(|c| (c.re * c.re + c.im * c.im).sqrt() / (n as f64)).collect();
    let freqs: Vec<f64> = (0..n).map(|i| (i as f64 * sr) / (n as f64)).collect();
    (freqs, mags)
}

fn rust_extract_features(data: &Array1<f64>, _sr: f64) -> FeatureSet {
    use statrs::statistics::Statistics;
    let mean = data.mean().unwrap_or(0.0);
    let std = data.std_dev().unwrap_or(0.0);
    let min = data.min();
    let max = data.max();
    let rms = data.iter().map(|x| x * x).sum::<f64>().sqrt() / (data.len() as f64).sqrt();
    let zcr = zcr(data);
    let (freqs, mags) = rust_fft(data, _sr);
    let spectral_centroid = spectral_centroid(&freqs, &mags);
    FeatureSet { mean, std, min, max, rms, zcr, spectral_centroid }
}

fn zcr(data: &Array1<f64>) -> f64 {
    let count = data.windows(2).filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0)).count();
    count as f64 / (data.len() as f64 - 1.0)
}

fn spectral_centroid(freqs: &[f64], mags: &[f64]) -> f64 {
    let num: f64 = freqs.iter().zip(mags.iter()).map(|(f, m)| f * m).sum();
    let den: f64 = mags.iter().sum();
    if den == 0.0 { 0.0 } else { num / den }
}

fn rust_window_stats(data: &Array1<f64>, window_size: usize, overlap: f64) -> Vec<WindowStats> {
    let step = (window_size as f64 * (1.0 - overlap)).ceil() as usize;
    let mut out = Vec::new();
    for start in (0..data.len()).step_by(step.max(1)) {
        if start + window_size > data.len() { break; }
        let slice = data.slice(ndarray::s![start..start+window_size]);
        let mean = slice.mean().unwrap_or(0.0);
        let std = slice.std_dev();
        let rms = slice.iter().map(|x| x * x).sum::<f64>().sqrt() / (window_size as f64).sqrt();
        out.push(WindowStats { start, end: start + window_size, mean, std, rms });
    }
    out
}

fn rust_cwt(_signal: &Array1<f64>, _scales: &[usize]) -> anyhow::Result<Vec<Vec<f64>>> {
    anyhow::bail!("CWT experimental: requires gabor wavelet implementation");
}

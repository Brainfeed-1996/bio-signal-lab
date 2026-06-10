use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowType {
    Rectangular,
    Hamming,
    Hann,
    Blackman,
    FlatTop,
    Kaiser,
    Tukey,
}

impl Default for WindowType {
    fn default() -> Self {
        Self::Rectangular
    }
}

impl WindowType {
    pub fn coefs(&self, n: usize, alpha: f64) -> Vec<f64> {
        match self {
            Self::Rectangular => vec![1.0; n],
            Self::Hamming => (0..n)
                .map(|i| 0.54 - 0.46 * (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos())
                .collect(),
            Self::Hann => (0..n)
                .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()))
                .collect(),
            Self::Blackman => (0..n)
                .map(|i| {
                    0.42 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()
                        + 0.08 * (4.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()
                })
                .collect(),
            Self::FlatTop => (0..n)
                .map(|i| {
                    let x = 2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64;
                    0.21557895 - 0.41663158 * x.cos() + 0.277263158 * (2.0 * x).cos()
                        - 0.083578947 * (3.0 * x).cos() + 0.006947368 * (4.0 * x).cos()
                })
                .collect(),
            Self::Kaiser => {
                let bessel = Self::bessel_i0(std::f64::consts::PI * alpha);
                (0..n)
                    .map(|i| {
                        let t = 2.0 * i as f64 / (n - 1) as f64 - 1.0;
                        Self::bessel_i0(std::f64::consts::PI * alpha * (1.0 - t * t).sqrt())
                            / bessel
                    })
                    .collect()
            }
            Self::Tukey => {
                let mut c = vec![0.0; n];
                let border = (alpha * (n - 1) as f64 / 2.0).round() as usize;
                for i in 0..n {
                    c[i] = if i < border || i >= n - border {
                        0.5 * (1.0 + (std::f64::consts::PI / alpha * ((2.0 * i as f64) / (n - 1) as f64 - 1.0)).cos())
                    } else {
                        1.0
                    };
                }
                c
            }
            _ => vec![1.0; n],
        }
    }

    fn bessel_i0(x: f64) -> f64 {
        let mut sum = 1.0;
        let mut term = 1.0;
        let eps = 1e-10;
        let k = 1;
        let x2 = x * x / 4.0;
        for _ in 1..100 {
            term *= x2 / (k * k) as f64;
            if term.abs() < eps {
                break;
            }
            sum += term;
        }
        sum
    }

    pub fn normalize_coefs(&self, coefs: &mut Vec<f64>) {
        let w_sum: f64 = coefs.iter().map(|c| c * c).sum();
        let norm = (w_sum / coefs.len() as f64).sqrt();
        if norm > 0.0 {
            for c in coefs.iter_mut() {
                *c /= norm;
            }
        }
    }

    pub fn apply(&self, signal: &[f64], padding: bool) -> Vec<f64> {
        let n = signal.len();
        if n == 0 {
            return Vec::new();
        }
        let coefs = self.coefs(n, 5.0);
        self.normalize_coefs(&mut coefs);

        if padding {
            let padded_len = n * 3;
            let mut padded = vec![0.0; padded_len];
            padded[n..2 * n].copy_from_slice(signal);
            let mut out = vec![0.0; n];
            for i in 0..n {
                let mut sum = 0.0;
                for j in 0..n {
                    sum += signal[j] * coefs[n + i - j];
                }
                out[i] = sum;
            }
            out
        } else {
            let mut out = vec![0.0; n];
            for i in 0..n {
                let mut sum = 0.0;
                for j in 0..n {
                    if i >= j {
                        sum += signal[i - j] * coefs[j];
                    }
                }
                out[i] = sum;
            }
            out
        }
    }
}

impl PartialOrd for WindowType {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for WindowType {
    fn cmp(&self, _other: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl Hash for WindowType {
    fn hash<H: std::hash::Hasher>(&self, _state: &mut H) {}

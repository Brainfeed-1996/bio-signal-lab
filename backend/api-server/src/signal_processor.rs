use crate::models::*;
use crate::signal_core::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use chrono::Utc;

#[derive(Clone, Default)]
pub struct PipelineEngine {
    pub jobs: Arc<RwLock<HashMap<String, AnalysisJob>>>,
}

impl PipelineEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn submit_job(&self, pipeline: PipelineRequest) -> AnalysisJob {
        let job = AnalysisJob {
            id: Uuid::new_v4().to_string(),
            pipeline,
            status: JobStatus::Pending,
            progress: 0.0,
            result: None,
            error: None,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        };
        self.jobs.write().await.insert(job.id.clone(), job.clone());
        job
    }

    pub async fn run_job(&self, job_id: &str, signal_data: &[Vec<f64>], sample_rate: f64) -> anyhow::Result<serde_json::Value> {
        let mut jobs = self.jobs.write().await;
        let job = jobs.get_mut(job_id).ok_or_else(|| anyhow::anyhow!("Job not found"))?;
        job.status = JobStatus::Running;
        job.updated_at = Utc::now().to_rfc3339();
        drop(jobs);

        let mut results: Vec<FeatureResult> = Vec::new();
        let total = self.pipeline.steps.len();

        for (step_idx, step) in self.pipeline.steps.iter().enumerate() {
            match step {
                PipelineStep::Filter { config } => {
                    for ch in signal_data.iter_mut() {
                        let _ = butterworth_bandpass(ch, config.cutoff_low_hz, config.cutoff_high_hz.unwrap_or(config.cutoff_low_hz), sample_rate, config.order);
                    }
                }
                PipelineStep::Preprocess { config } => {
                    for ch in signal_data.iter_mut() {
                        let cfg = NormalizationConfig::default();
                        match config.normalize.as_deref() {
                            Some("zscore") => normalize_zscore(ch, cfg.clip),
                            Some("minmax") => normalize_minmax(ch, Some((0.0, 1.0))),
                            _ => {}
                        }
                        if let Some(target_sr) = config.resample {
                            *ch = resample_linear(ch, sample_rate, target_sr);
                        }
                        if let Some(freq) = config.notch_hz {
                            notch_filter(ch, freq, sample_rate, 30.0);
                        }
                    }
                }
                PipelineStep::Segment { config } => {
                    let window_results: Vec<FeatureResult> = signal_data.iter().enumerate().flat_map(|(ch_idx, ch)| {
                        let windows = segment_signal(ch, config);
                        windows.into_iter().map(|w| {
                            let features = FeatureSet::new(self.pipeline.pipeline.signal_id.clone(), w.start, w.end, sample_rate, &w.data);
                            FeatureResult {
                                signal_id: self.pipeline.pipeline.signal_id.clone(),
                                channel: ch_idx,
                                channel_name: format!("ch{}", ch_idx + 1),
                                features: HashMap::from([
                                    ("mean".to_string(), serde_json::json!(features.time.mean)),
                                    ("std".to_string(), serde_json::json!(features.time.std)),
                                    ("rms".to_string(), serde_json::json!(features.time.rms)),
                                    ("zcr".to_string(), serde_json::json!(features.time.zcr)),
                                    ("entropy".to_string(), serde_json::json!(features.time.entropy)),
                                    ("spectral_centroid".to_string(), serde_json::json!(features.freq.spectral_centroid)),
                                    ("dominant_freq".to_string(), serde_json::json!(features.freq.dominant_freq)),
                                ]),
                                window: Some(WindowSummary {
                                    start_sample: w.start,
                                    end_sample: w.end,
                                    start_time_sec: w.start as f64 / sample_rate,
                                    end_time_sec: w.end as f64 / sample_rate,
                                }),
                            }
                        }).collect()
                    }).collect();
                    results = window_results;
                }
                PipelineStep::Features { .. } => {
                    for r in results.iter_mut() {
                        let ch_idx = r.channel;
                        if let Some(signal) = signal_data.get(ch_idx) {
                            let features = FeatureSet::new(self.pipeline.pipeline.signal_id.clone(), 0, signal.len(), sample_rate, signal);
                            r.features.insert("mean".to_string(), serde_json::json!(features.time.mean));
                            r.features.insert("std".to_string(), serde_json::json!(features.time.std));
                            r.features.insert("rms".to_string(), serde_json::json!(features.time.rms));
                            r.features.insert("entropy".to_string(), serde_json::json!(features.time.entropy));
                            r.features.insert("spectral_centroid".to_string(), serde_json::json!(features.freq.spectral_centroid));
                            r.features.insert("dominant_freq".to_string(), serde_json::json!(features.freq.dominant_freq));
                            r.features.insert("kurtosis".to_string(), serde_json::json!(features.time.kurtosis));
                            r.features.insert("skewness".to_string(), serde_json::json!(features.time.skewness));
                            r.features.insert("peak_to_peak".to_string(), serde_json::json!(features.time.peak_to_peak));
                            r.features.insert("crest_factor".to_string(), serde_json::json!(features.time.crest_factor));
                        }
                    }
                }
                PipelineStep::Detect { config } => {
                    for (ch_idx, ch) in signal_data.iter().enumerate() {
                        let thresholds = adaptive_threshold(ch, config);
                        let detections = detect_peaks(ch, &thresholds, config);
                        results.push(FeatureResult {
                            signal_id: self.pipeline.pipeline.signal_id.clone(),
                            channel: ch_idx,
                            channel_name: format!("ch{}", ch_idx + 1),
                            features: HashMap::new(),
                            window: None,
                        });
                    }
                }
            }

            let mut jobs = self.jobs.write().await;
            if let Some(job) = jobs.get_mut(job_id) {
                job.progress = ((step_idx + 1) as f64 / total as f64) * 100.0;
                job.updated_at = Utc::now().to_rfc3339();
            }
        }

        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            job.status = JobStatus::Completed;
            job.progress = 100.0;
            job.updated_at = Utc::now().to_rfc3339();
            job.result = Some(serde_json::json!({
                "features": results,
                "num_features": results.len(),
                "pipeline_length": total,
            }));
        }

        Ok(serde_json::json!({
            "results": results,
            "status": "completed"
        }))
    }
}

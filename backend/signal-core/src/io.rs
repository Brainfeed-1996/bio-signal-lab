use std::path::Path;

pub fn load_csv_signal(path: &Path) -> anyhow::Result<(SignalMetadata, Vec<Vec<f64>>)> {
    let content = std::fs::read_to_string(path)?;
    let mut reader = csv::Reader::from_reader(content.as_bytes());
    let headers = reader.headers()?.clone();
    let channel_names: Vec<String> = headers.iter().skip(1).map(|s| s.to_string()).collect();
    let mut data: Vec<Vec<f64>> = vec![Vec::new(); channel_names.len()];
    for result in reader.records() {
        let record = result?;
        for (i, field) in record.iter().skip(1).enumerate() {
            if let Ok(val) = field.parse::<f64>() {
                data[i].push(val);
            }
        }
    }
    let num_samples = data.first().map(|c| c.len()).unwrap_or(0);
    let meta = SignalMetadata {
        file_name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
        format: SignalFormat::CSV,
        sample_rate_hz: None,
        num_channels: channel_names.len(),
        num_samples,
        duration_sec: 0.0,
        channel_names,
        units: vec!["mV".to_string(); channel_names.len()],
        start_time: None,
    };
    Ok((meta, data))
}

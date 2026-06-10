use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

fn bench_fft(c: &mut Criterion) {
    let sizes = vec![512, 1024, 2048, 4096, 8192];
    let mut group = c.benchmark_group("fft");
    for size in sizes {
        let data: Vec<f64> = (0..size).map(|i| (2.0 * std::f64::consts::PI * 10.0 * i as f64 / size as f64).sin()).collect();
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                let result = signal_core::transform::compute_fft(black_box(&data), 1000.0);
                black_box(result);
            });
        });
    }
    group.finish();
}

fn bench_filter(c: &mut Criterion) {
    let data: Vec<f64> = (0..10000).map(|i| (i as f64 / 100.0).sin() + 0.1 * (i as f64 / 10.0).sin()).collect();
    c.bench_function("savgol_1000", |b| {
        b.iter(|| {
            let result = signal_core::filters::savitzky_golay(black_box(&data), 11, 3);
            black_box(result);
        });
    });
}

fn bench_feature_extraction(c: &mut Criterion) {
    let data: Vec<f64> = (0..2048).map(|i| (2.0 * std::f64::consts::PI * 20.0 * i as f64 / 2048.0).sin()).collect();
    c.bench_function("features_2048", |b| {
        b.iter(|| {
            let result = signal_core::features::FeatureSet::new("bench".into(), 0, data.len(), 1000.0, black_box(&data));
            black_box(result);
        });
    });
}

fn bench_segmentation(c: &mut Criterion) {
    let data: Vec<f64> = (0..10000).map(|i| (i as f64 / 100.0).sin()).collect();
    let cfg = signal_core::segmentation::WindowConfig {
        window_size_samples: 512,
        overlap_samples: 128,
        sample_rate_hz: 1000.0,
        padding: false,
        center: false,
        step_samples: 384,
    };
    c.bench_function("segment_10000", |b| {
        b.iter(|| {
            let result = signal_core::segmentation::segment_signal(black_box(&data), &cfg);
            black_box(result);
        });
    });
}

criterion_group!(benches, bench_fft, bench_filter, bench_feature_extraction, bench_segmentation);
criterion_main!(benches);

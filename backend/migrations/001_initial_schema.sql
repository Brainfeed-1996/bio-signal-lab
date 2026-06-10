CREATE EXTENSION IF NOT EXISTS timescaledb CASCADE;

CREATE TABLE IF NOT EXISTS signals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    description TEXT,
    format TEXT NOT NULL DEFAULT 'json',
    sample_rate_hz DOUBLE PRECISION,
    num_channels INTEGER NOT NULL DEFAULT 1,
    num_samples BIGINT NOT NULL DEFAULT 0,
    duration_sec DOUBLE PRECISION,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

SELECT create_hypertable('signals', 'created_at', if_not_exists => TRUE);

CREATE TABLE IF NOT EXISTS signal_data (
    id BIGSERIAL PRIMARY KEY,
    signal_id UUID NOT NULL REFERENCES signals(id) ON DELETE CASCADE,
    channel INTEGER NOT NULL,
    timestamp_ms BIGINT NOT NULL,
    value DOUBLE PRECISION NOT NULL
);

SELECT create_hypertable('signal_data', 'timestamp_ms', if_not_exists => TRUE);

CREATE UNIQUE INDEX IF NOT EXISTS ux_signal_data_signal_channel_timestamp
    ON signal_data (signal_id, channel, timestamp_ms);

CREATE TABLE IF NOT EXISTS features (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    signal_id UUID NOT NULL REFERENCES signals(id) ON DELETE CASCADE,
    channel INTEGER NOT NULL,
    window_start BIGINT NOT NULL,
    window_end BIGINT NOT NULL,
    sample_rate_hz DOUBLE PRECISION,
    features JSONB NOT NULL,
    computed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

SELECT create_hypertable('features', 'computed_at', if_not_exists => TRUE);

CREATE TABLE IF NOT EXISTS analysis_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    signal_id UUID NOT NULL REFERENCES signals(id) ON DELETE CASCADE,
    pipeline JSONB NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    progress DOUBLE PRECISION DEFAULT 0.0,
    result JSONB,
    error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS annotations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    signal_id UUID NOT NULL REFERENCES signals(id) ON DELETE CASCADE,
    channel INTEGER NOT NULL,
    start_sample BIGINT NOT NULL,
    end_sample BIGINT NOT NULL,
    label TEXT NOT NULL,
    notes TEXT,
    author TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

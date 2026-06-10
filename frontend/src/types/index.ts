export interface Signal {
  id: string;
  name: string;
  description: string;
  format: string;
  sampleRateHz: number;
  numChannels: number;
  numSamples: number;
  durationSec: number;
  createdAt: string;
}

export interface SignalIngestRequest {
  name: string;
  description?: string;
  format: string;
  sampleRateHz?: number;
  channels: string[];
  data: number[][];
}

export interface SignalResponse {
  id: string;
  name: string;
  description: string;
  format: string;
  sampleRateHz: number;
  numChannels: number;
  numSamples: number;
  durationSec: number;
  createdAt: string;
}

export interface FeatureSet {
  signalId: string;
  channel: number;
  channelName: string;
  features: Record<string, number>;
  window?: WindowSummary;
}

export interface WindowSummary {
  startSample: number;
  endSample: number;
  startTimeSec: number;
  endTimeSec: number;
}

export interface PipelineStep {
  type: 'filter' | 'preprocess' | 'segment' | 'features' | 'detect';
  config: Record<string, unknown>;
}

export interface PipelineRequest {
  signalId: string;
  steps: PipelineStep[];
}

export interface AnalysisJob {
  id: string;
  pipeline: PipelineRequest;
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
  progress: number;
  result: unknown;
  error?: string;
  createdAt: string;
  updatedAt: string;
}

export interface Annotation {
  id: string;
  signalId: string;
  channel: number;
  startSample: number;
  endSample: number;
  label: string;
  notes?: string;
  author?: string;
  createdAt: string;
}

export interface SpectrogramData {
  freqs: number[];
  times: number[];
  magnitudes: number[][];
  sampleRate: number;
}

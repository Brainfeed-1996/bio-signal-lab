import axios from 'axios';

export const api = axios.create({
  baseURL: '/api/v1',
  headers: {
    'Content-Type': 'application/json',
  },
});

api.interceptors.request.use((config) => {
  const apiKey = localStorage.getItem('apiKey');
  if (apiKey) {
    config.headers['X-API-Key'] = apiKey;
  }
  return config;
});

export interface SignalListResponse {
  signals: Array<{
    id: string;
    name: string;
    numChannels: number;
    numSamples: number;
    createdAt: string;
  }>;
  total: number;
}

export interface FeatureResponse {
  signalId: string;
  features: Array<{
    channel: number;
    channelName: string;
    features: Record<string, number>;
  }>;
}

export default api;

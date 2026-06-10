import { create } from 'zustand';
import { devtools } from 'zustand/middleware';
import type { Signal, AnalysisJob, Annotation, SpectrogramData } from '@/types';

interface AppState {
  signals: Signal[];
  selectedSignal: Signal | null;
  jobs: AnalysisJob[];
  annotations: Map<string, Annotation[]>;
  spectrogram: SpectrogramData | null;
  isLoading: boolean;
  error: string | null;

  setSignals: (signals: Signal[]) => void;
  addSignal: (signal: Signal) => void;
  selectSignal: (id: string | null) => void;
  removeSignal: (id: string) => void;
  setJobs: (jobs: AnalysisJob[]) => void;
  addJob: (job: AnalysisJob) => void;
  updateJob: (id: string, updates: Partial<AnalysisJob>) => void;
  setAnnotations: (signalId: string, annotations: Annotation[]) => void;
  setSpectrogram: (data: SpectrogramData | null) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;
}

export const useStore = create<AppState>()(
  devtools(
    (set, get) => ({
      signals: [],
      selectedSignal: null,
      jobs: [],
      annotations: new Map(),
      spectrogram: null,
      isLoading: false,
      error: null,

      setSignals: (signals) => set({ signals }),
      addSignal: (signal) => set((s) => ({ signals: [...s.signals, signal] })),
      selectSignal: (id) => {
        const signal = get().signals.find((s) => s.id === id) ?? null;
        set({ selectedSignal: signal });
      },
      removeSignal: (id) => set((s) => ({ signals: s.signals.filter((sig) => sig.id !== id) })),
      setJobs: (jobs) => set({ jobs }),
      addJob: (job) => set((s) => ({ jobs: [...s.jobs, job] })),
      updateJob: (id, updates) => set((s) => ({
        jobs: s.jobs.map((j) => (j.id === id ? { ...j, ...updates } : j)),
      })),
      setAnnotations: (signalId, annotations) => {
        const newMap = new Map(get().annotations);
        newMap.set(signalId, annotations);
        set({ annotations: newMap });
      },
      setSpectrogram: (spectrogram) => set({ spectrogram }),
      setLoading: (isLoading) => set({ isLoading }),
      setError: (error) => set({ error }),
    }),
    { name: 'BioSignalStore' }
  )
);

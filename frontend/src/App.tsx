import { Routes, Route, Navigate } from 'react-router-dom';
import Dashboard from './components/Dashboard';
import SignalVisualizer from './components/SignalVisualizer';
import SpectrogramView from './components/SpectrogramView';
import AnnotationCanvas from './components/AnnotationCanvas';
import PipelineEditor from './components/PipelineEditor';
import AnalysisResults from './components/AnalysisResults';

export default function App() {
  return (
    <div className="min-h-screen bg-slate-900 text-slate-100 font-sans">
      <nav className="border-b border-slate-700 bg-slate-900/80 backdrop-blur-sm sticky top-0 z-50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex items-center justify-between h-16">
            <div className="flex items-center gap-3">
              <div className="w-8 h-8 rounded bg-gradient-to-br from-cyan-500 to-blue-600 flex items-center justify-center">
                <svg className="w-5 h-5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6m6 0h6m-6 0V9m0 0h6m-6 0v6m0 0H9m6 0h6" />
                </svg>
              </div>
              <span className="text-lg font-semibold font-mono text-cyan-400">Bio Signal Lab</span>
            </div>
            <div className="flex items-center gap-4 text-sm font-mono">
              <span className="text-slate-400">v0.1.0</span>
              <span className="px-2 py-1 rounded bg-slate-800 text-cyan-400 border border-slate-700">BETA</span>
            </div>
          </div>
        </div>
      </nav>

      <main>
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/signals/:id" element={<SignalVisualizer />} />
          <Route path="/signals/:id/spectrogram" element={<SpectrogramView />} />
          <Route path="/signals/:id/annotate" element={<AnnotationCanvas />} />
          <Route path="/pipeline" element={<PipelineEditor />} />
          <Route path="/results/:id" element={<AnalysisResults />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>
    </div>
  );
}

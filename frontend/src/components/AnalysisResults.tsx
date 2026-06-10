import { useParams } from 'react-router-dom';
import { useStore } from '@/store/useStore';

export default function AnalysisResults() {
  const { id } = useParams<{ id: string }>();
  const { jobs } = useStore();
  const job = jobs.find(j => j.id === id);

  if (!job) {
    return (
      <div className="max-w-7xl mx-auto px-4 py-6 text-center text-slate-400">
        Job non trouvé
      </div>
    );
  }

  return (
    <div className="max-w-7xl mx-auto px-4 py-6">
      <h1 className="text-2xl font-bold font-mono mb-6">Résultats d'analyse</h1>
      <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
        <pre className="text-xs font-mono text-slate-300 overflow-auto">
          {JSON.stringify(job.result, null, 2)}
        </pre>
      </div>
    </div>
  );
}

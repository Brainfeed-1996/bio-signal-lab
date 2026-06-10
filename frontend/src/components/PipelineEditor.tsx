import { useStore } from '@/store/useStore';

export default function PipelineEditor() {
  const { selectedSignal } = useStore();

  return (
    <div className="max-w-7xl mx-auto px-4 py-6">
      <h1 className="text-2xl font-bold font-mono mb-6">Éditeur de pipeline</h1>
      <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
        <div className="h-64 flex items-center justify-center text-slate-500">
          [Éditeur DAG de pipeline]
        </div>
      </div>
    </div>
  );
}

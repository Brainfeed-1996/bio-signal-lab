import { useParams } from 'react-router-dom';
import { useStore } from '@/store/useStore';

export default function AnnotationCanvas() {
  const { id } = useParams<{ id: string }>();
  const { selectedSignal } = useStore();

  return (
    <div className="max-w-7xl mx-auto px-4 py-6">
      <h1 className="text-2xl font-bold font-mono mb-6">Annotation</h1>
      <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
        <div className="h-64 flex items-center justify-center text-slate-500">
          [Canvas d'annotation - {selectedSignal?.name ?? id}]
        </div>
      </div>
    </div>
  );
}

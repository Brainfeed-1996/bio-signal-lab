import { useParams } from 'react-router-dom';
import { useState } from 'react';
import { useStore } from '@/store/useStore';
import api from '@/api/client';

export default function SignalVisualizer() {
  const { id } = useParams<{ id: string }>();
  const { selectedSignal, selectSignal, setLoading, setError } = useStore();
  const [data, setData] = useState<number[]>([]);

  useEffect(() => {
    if (id) selectSignal(id);
  }, [id, selectSignal]);

  useEffect(() => {
    if (!id) return;
    const fetchSignal = async () => {
      try {
        setLoading(true);
        const response = await api.get(`/signals/${id}`);
        setData(response.data.data?.[0] ?? []);
      } catch (err) {
        setError('Failed to load signal');
      } finally {
        setLoading(false);
      }
    };
    fetchSignal();
  }, [id, setLoading, setError]);

  if (!selectedSignal && !id) {
    return <div className="p-8 text-center text-slate-400">Sélectionnez un signal</div>;
  }

  return (
    <div className="max-w-7xl mx-auto px-4 py-6">
      <h1 className="text-2xl font-bold font-mono mb-6">Visualisation du signal</h1>
      <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
        <div className="h-96 flex items-center justify-center text-slate-500">
          [Visualisation du signal avec visx - {selectedSignal?.name ?? id}]
        </div>
      </div>
    </div>
  );
}

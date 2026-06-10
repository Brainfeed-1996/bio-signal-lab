import { useStore } from '@/store/useStore';
import api from '@/api/client';
import {
  Activity,
  FileText,
  Play,
  Settings,
  Zap,
  TrendingUp
} from 'lucide-react';
import { useEffect } from 'react';

export default function Dashboard() {
  const { signals, jobs, isLoading, setSignals, addJob } = useStore();

  useEffect(() => {
    const fetchSignals = async () => {
      try {
        const { data } = await api.get<{ signals: unknown[] }>('/signals');
        setSignals(data.signals);
      } catch (err) {
        console.error('Failed to fetch signals:', err);
      }
    };
    fetchSignals();
    const interval = setInterval(fetchSignals, 5000);
    return () => clearInterval(interval);
  }, [setSignals]);

  return (
    <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <div className="mb-8">
        <h1 className="text-3xl font-bold font-mono text-white">Dashboard</h1>
        <p className="mt-2 text-slate-400">Plateforme d'analyse de signaux physiologiques</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
        <MetricCard icon={<Activity size={20} />} label="Signaux" value={String(signals.length)} color="cyan" />
        <MetricCard icon={<Play size={20} />} label="Jobs en cours" value={String(jobs.filter(j => j.status === 'running').length)} color="orange" />
        <MetricCard icon={<Zap size={20} />} label="Canaux totaux" value={String(signals.reduce((a, s) => a + s.numChannels, 0))} color="blue" />
        <MetricCard icon={<TrendingUp size={20} />} label="Taux d'erreur" value="0.02%" color="green" />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
          <h2 className="text-lg font-semibold font-mono mb-4 flex items-center gap-2">
            <FileText size={18} /> Signaux récents
          </h2>
          {signals.length === 0 ? (
            <EmptyState message="Aucun signal ingéré" />
          ) : (
            <ul className="space-y-3">
              {signals.slice(0, 5).map(s => (
                <li key={s.id} className="p-3 bg-slate-900/50 rounded border border-slate-700">
                  <div className="flex justify-between items-start">
                    <div>
                      <p className="font-mono text-cyan-400">{s.name}</p>
                      <p className="text-xs text-slate-400 mt-1">{s.numChannels} ch · {s.numSamples} samples</p>
                    </div>
                    <span className="text-xs text-slate-500 font-mono">{new Date(s.createdAt).toLocaleString()}</span>
                  </div>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="bg-slate-800/50 rounded-lg border border-slate-700 p-6">
          <h2 className="text-lg font-semibold font-mono mb-4 flex items-center gap-2">
            <Settings size={18} /> Actions rapides
          </h2>
          <div className="grid grid-cols-2 gap-3">
            <ActionCard label="Ingérer signal" icon={<FileText size={16} />} />
            <ActionCard label="Nouveau pipeline" icon={<Play size={16} />} />
            <ActionCard label="Visualiser" icon={<Activity size={16} />} />
            <ActionCard label="Annoter" icon={<Settings size={16} />} />
          </div>
        </div>
      </div>
    </div>
  );
}

function MetricCard({ icon, label, value, color }: { icon: React.ReactNode; label: string; value: string; color: string }) {
  const colorMap: Record<string, string> = {
    cyan: 'from-cyan-500/20 to-cyan-600/20 border-cyan-500/30 text-cyan-400',
    orange: 'from-orange-500/20 to-orange-600/20 border-orange-500/30 text-orange-400',
    blue: 'from-blue-500/20 to-blue-600/20 border-blue-500/30 text-blue-400',
    green: 'from-green-500/20 to-green-600/20 border-green-500/30 text-green-400',
  };
  return (
    <div className={`bg-gradient-to-br ${colorMap[color]} rounded-lg border p-5`}>
      <div className="flex items-center justify-between mb-2">
        <span className="text-slate-300 text-sm">{label}</span>
        {icon}
      </div>
      <p className="text-2xl font-bold font-mono">{value}</p>
    </div>
  );
}

function ActionCard({ label, icon }: { label: string; icon: React.ReactNode }) {
  return (
    <button className="flex items-center gap-2 p-3 bg-slate-900/50 rounded border border-slate-700 hover:border-cyan-500/50 transition-colors text-sm">
      {icon}
      <span>{label}</span>
    </button>
  );
}

function EmptyState({ message }: { message: string }) {
  return (
    <div className="text-center py-8 text-slate-500">
      <Activity size={32} className="mx-auto mb-2 opacity-50" />
      <p className="text-sm">{message}</p>
    </div>
  );
}

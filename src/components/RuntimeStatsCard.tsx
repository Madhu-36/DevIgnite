import React, { useMemo } from 'react';
import { CheckCircle2, Layers, Pin, ShieldCheck } from 'lucide-react';
import { useDevIgniteStore } from '../store/useDevIgniteStore';
import { SupportedTool } from '../types';

const TOOL_ORDER: SupportedTool[] = ['node', 'python', 'go', 'rust'];

const TOOL_LABELS: Record<SupportedTool, string> = {
  node: 'Node.js',
  python: 'Python',
  go: 'Go',
  rust: 'Rust',
};

const TOOL_BADGE_STYLES: Record<SupportedTool, string> = {
  node: 'text-emerald-300 bg-emerald-500/10 border-emerald-500/30',
  python: 'text-amber-300 bg-amber-500/10 border-amber-500/30',
  go: 'text-cyan-300 bg-cyan-500/10 border-cyan-500/30',
  rust: 'text-orange-300 bg-orange-500/10 border-orange-500/30',
};

export const RuntimeStatsCard: React.FC = () => {
  const { runtimes, pinnedVersions, diagnostics } = useDevIgniteStore();

  const stats = useMemo(() => {
    const activeCount = runtimes.filter((r) => r.is_active).length;
    const perTool = TOOL_ORDER.map((tool) => {
      const matching = runtimes.filter((r) => r.tool_name.toLowerCase() === tool);
      const activeRuntime = matching.find((r) => r.is_active);
      return {
        tool,
        label: TOOL_LABELS[tool],
        count: matching.length,
        activeVersion: activeRuntime?.version ?? null,
      };
    });

    return {
      totalInstalled: runtimes.length,
      activeCount,
      pinnedCount: pinnedVersions.length,
      healthScore: diagnostics?.health_score ?? null,
      perTool,
    };
  }, [runtimes, pinnedVersions, diagnostics]);

  return (
    <section
      aria-label="Runtime inventory summary"
      className="rounded-xl border border-slate-800 bg-slate-900/60 p-4 shadow-sm"
    >
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex flex-wrap items-center gap-6">
          <div className="flex items-center gap-2.5">
            <div className="rounded-lg bg-indigo-500/10 p-2 text-indigo-400">
              <Layers className="h-4 w-4" />
            </div>
            <div>
              <p className="text-[11px] uppercase tracking-wider text-slate-400">Installed</p>
              <p className="text-lg font-semibold text-slate-100">{stats.totalInstalled}</p>
            </div>
          </div>

          <div className="flex items-center gap-2.5">
            <div className="rounded-lg bg-emerald-500/10 p-2 text-emerald-400">
              <CheckCircle2 className="h-4 w-4" />
            </div>
            <div>
              <p className="text-[11px] uppercase tracking-wider text-slate-400">Active Shims</p>
              <p className="text-lg font-semibold text-slate-100">{stats.activeCount}</p>
            </div>
          </div>

          <div className="flex items-center gap-2.5">
            <div className="rounded-lg bg-amber-500/10 p-2 text-amber-400">
              <Pin className="h-4 w-4" />
            </div>
            <div>
              <p className="text-[11px] uppercase tracking-wider text-slate-400">Pinned</p>
              <p className="text-lg font-semibold text-slate-100">{stats.pinnedCount}</p>
            </div>
          </div>

          {stats.healthScore !== null && (
            <div className="flex items-center gap-2.5">
              <div className="rounded-lg bg-cyan-500/10 p-2 text-cyan-400">
                <ShieldCheck className="h-4 w-4" />
              </div>
              <div>
                <p className="text-[11px] uppercase tracking-wider text-slate-400">Health</p>
                <p className="text-lg font-semibold text-slate-100">{stats.healthScore}/100</p>
              </div>
            </div>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {stats.perTool.map((item) => (
            <div
              key={item.tool}
              className={`flex items-center gap-2 rounded-lg border px-2.5 py-1 text-xs ${TOOL_BADGE_STYLES[item.tool]}`}
            >
              <span className="font-medium">{item.label}</span>
              <span className="rounded bg-slate-950/50 px-1.5 py-0.5 font-mono text-[11px]">
                {item.count}
              </span>
              {item.activeVersion && (
                <span className="font-mono text-[11px] opacity-85">v{item.activeVersion}</span>
              )}
            </div>
          ))}
        </div>
      </div>
    </section>
  );
};

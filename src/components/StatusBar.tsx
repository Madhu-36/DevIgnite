import React from 'react';
import { Cpu, FolderOpen, HelpCircle } from 'lucide-react';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

interface StatusBarProps {
  onOpenHelp: () => void;
}

export const StatusBar: React.FC<StatusBarProps> = ({ onOpenHelp }) => {
  const { systemInfo, runtimes, diagnostics } = useDevIgniteStore();
  const activeCount = runtimes.filter((rt) => rt.is_active).length;

  return (
    <footer className="mt-8 border-t border-gray-800/80 pt-4 pb-2 flex flex-wrap items-center justify-between gap-3 text-xs text-gray-400">
      <div className="flex flex-wrap items-center gap-4">
        <span className="inline-flex items-center space-x-1.5 font-mono">
          <Cpu size={13} className="text-blue-400" />
          <span>
            {systemInfo ? `${systemInfo.os}/${systemInfo.arch}` : 'host/unknown'}
          </span>
        </span>

        {systemInfo?.devignite_root && (
          <span
            className="inline-flex items-center space-x-1.5 font-mono max-w-xs truncate"
            title={systemInfo.devignite_root}
          >
            <FolderOpen size={13} className="text-amber-400 shrink-0" />
            <span className="truncate">{systemInfo.devignite_root}</span>
          </span>
        )}

        <span className="text-gray-500">
          {activeCount} active runtime{activeCount === 1 ? '' : 's'}
          {diagnostics ? ` · Health ${diagnostics.health_score}/100` : ''}
        </span>
      </div>

      <button
        type="button"
        onClick={onOpenHelp}
        className="inline-flex items-center space-x-1.5 text-gray-400 hover:text-white transition-colors px-2 py-1 rounded-md hover:bg-gray-800/70"
      >
        <HelpCircle size={13} className="text-gray-400" />
        <span>Shortcuts</span>
        <kbd className="px-1.5 py-0.5 text-[10px] font-mono bg-gray-900 border border-gray-700 rounded text-gray-300">
          Shift+?
        </kbd>
      </button>
    </footer>
  );
};

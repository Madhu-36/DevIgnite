import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Link2, RefreshCw, Check, ArrowRight } from 'lucide-react';
import { RuntimeAlias } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  initialTool?: string;
}

export const RuntimeAliasesModal: React.FC<Props> = ({
  isOpen,
  onClose,
  initialTool = 'node',
}) => {
  const [selectedTool, setSelectedTool] = useState(initialTool);
  const [aliases, setAliases] = useState<RuntimeAlias[]>([]);
  const [loading, setLoading] = useState(false);
  const [synced, setSynced] = useState(false);

  useEffect(() => {
    if (isOpen) {
      setLoading(true);
      invoke<RuntimeAlias[]>('get_runtime_aliases', { tool: selectedTool })
        .then((data) => setAliases(data))
        .catch((e) => console.error(e))
        .finally(() => setLoading(false));
    }
  }, [isOpen, selectedTool]);

  const handleSync = async () => {
    try {
      await invoke('sync_aliases', { tool: selectedTool });
      setSynced(true);
      setTimeout(() => setSynced(false), 2500);
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Symlink Binary Aliases" maxWidth="max-w-lg">
      <div className="space-y-4">
        {/* Tool selector */}
        <div className="flex space-x-2 border-b border-gray-700 pb-2">
          {['node', 'python', 'go', 'rust'].map((tool) => (
            <button
              key={tool}
              onClick={() => setSelectedTool(tool)}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium capitalize transition-colors ${
                selectedTool === tool
                  ? 'bg-blue-600 text-white'
                  : 'text-gray-400 hover:text-white hover:bg-gray-800'
              }`}
            >
              {tool}
            </button>
          ))}
        </div>

        <p className="text-xs text-gray-400">
          DevIgnite automatically routes related companion binaries into <code className="text-gray-300">~/.devignite/bin/</code> so your scripts and package managers work without reconfiguration.
        </p>

        {loading ? (
          <div className="p-6 text-center text-xs text-gray-400">Loading aliases...</div>
        ) : aliases.length === 0 ? (
          <div className="p-6 text-center text-xs text-gray-400">No aliases configured.</div>
        ) : (
          <div className="space-y-2">
            {aliases.map((alias, idx) => (
              <div
                key={idx}
                className="bg-gray-900 border border-gray-800 p-3 rounded-lg flex items-center justify-between text-xs"
              >
                <div className="flex items-center space-x-2">
                  <div className="p-1.5 bg-blue-500/10 text-blue-400 rounded">
                    <Link2 size={13} />
                  </div>
                  <span className="font-mono text-gray-300">{alias.binary_name}</span>
                  <ArrowRight size={12} className="text-gray-600" />
                  <span className="font-mono text-white font-semibold">{alias.alias_name}</span>
                </div>
                <span className="text-[10px] bg-green-500/10 text-green-400 border border-green-500/20 px-2 py-0.5 rounded-full font-mono">
                  Active Link
                </span>
              </div>
            ))}
          </div>
        )}

        <div className="pt-3 border-t border-gray-700 flex justify-between items-center">
          <button
            onClick={handleSync}
            disabled={synced}
            className="flex items-center space-x-1.5 px-3 py-1.5 bg-gray-800 hover:bg-gray-700 text-xs font-medium text-white rounded-lg transition-colors border border-gray-700 disabled:opacity-50"
          >
            {synced ? <Check size={13} className="text-green-400" /> : <RefreshCw size={13} />}
            <span>{synced ? 'Aliases Synced!' : 'Resync Aliases'}</span>
          </button>

          <button
            onClick={onClose}
            className="px-4 py-1.5 text-xs text-gray-300 hover:text-white bg-blue-600 hover:bg-blue-500 rounded-lg transition-colors"
          >
            Done
          </button>
        </div>
      </div>
    </Modal>
  );
};

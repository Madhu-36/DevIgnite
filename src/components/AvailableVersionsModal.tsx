import React, { useEffect, useState, useMemo } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Tag, Calendar, Plus, Search, CheckCircle2 } from 'lucide-react';
import { RemoteVersion } from '../types';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  onInstalled?: (tool: string, version: string) => void;
}

export const AvailableVersionsModal: React.FC<Props> = ({ isOpen, onClose, onInstalled }) => {
  const [versions, setVersions] = useState<RemoteVersion[]>([]);
  const [activeTab, setActiveTab] = useState('node');
  const [query, setQuery] = useState('');
  const [ltsOnly, setLtsOnly] = useState(false);
  const [loading, setLoading] = useState(false);
  const { installRuntime, runtimes, isLoading } = useDevIgniteStore();

  useEffect(() => {
    if (isOpen) {
      setLoading(true);
      invoke<RemoteVersion[]>('list_available_remote_versions', { tool: activeTab })
        .then((data) => setVersions(data))
        .catch((err) => console.error(err))
        .finally(() => setLoading(false));
    }
  }, [isOpen, activeTab]);

  const filteredVersions = useMemo(() => {
    const q = query.trim().toLowerCase();
    return versions.filter((v) => {
      if (ltsOnly && !v.lts) return false;
      if (!q) return true;
      return (
        v.version.toLowerCase().includes(q) ||
        (v.lts && v.lts.toLowerCase().includes(q)) ||
        v.tool_name.toLowerCase().includes(q)
      );
    });
  }, [versions, query, ltsOnly]);

  const handleQuickInstall = async (item: RemoteVersion) => {
    try {
      await installRuntime(item.tool_name, item.version);
      if (onInstalled) {
        onInstalled(item.tool_name, item.version);
      }
      onClose();
    } catch (e) {
      console.error('Install error:', e);
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Browse Remote Runtime Catalog" maxWidth="max-w-2xl">
      <div className="space-y-4">
        {/* Language Tabs */}
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-gray-700 pb-2">
          <div className="flex space-x-2">
            {['node', 'python', 'go', 'rust'].map((tool) => (
              <button
                key={tool}
                onClick={() => setActiveTab(tool)}
                className={`px-3 py-1.5 rounded-lg text-xs font-medium capitalize transition-colors ${
                  activeTab === tool
                    ? 'bg-blue-600 text-white'
                    : 'text-gray-400 hover:text-white hover:bg-gray-800'
                }`}
              >
                {tool}
              </button>
            ))}
          </div>

          <label className="flex items-center space-x-1.5 text-xs text-gray-300 cursor-pointer">
            <input
              type="checkbox"
              checked={ltsOnly}
              onChange={(e) => setLtsOnly(e.target.checked)}
              className="w-3.5 h-3.5 text-blue-600 rounded bg-gray-800 border-gray-700"
            />
            <span>LTS / Stable only</span>
          </label>
        </div>

        {/* Search Input */}
        <div className="relative">
          <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter versions (e.g. 20.11, Iron, Stable)..."
            className="w-full bg-gray-950 border border-gray-700 rounded-lg pl-8 pr-3 py-1.5 text-xs text-white focus:outline-none focus:border-blue-500"
          />
        </div>

        {/* Version List */}
        <div className="space-y-2 max-h-80 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-8 text-center text-xs text-gray-400">Loading catalog...</div>
          ) : filteredVersions.length === 0 ? (
            <div className="p-8 text-center text-xs text-gray-400">No matching versions available.</div>
          ) : (
            filteredVersions.map((v) => {
              const isInstalled = runtimes.some(
                (r) =>
                  r.tool_name.toLowerCase() === v.tool_name.toLowerCase() &&
                  r.version === v.version
              );

              return (
                <div
                  key={`${v.tool_name}-${v.version}`}
                  className="bg-gray-900 border border-gray-800 p-3 rounded-lg flex items-center justify-between"
                >
                  <div className="space-y-1">
                    <div className="flex items-center space-x-2">
                      <span className="text-sm font-semibold text-white">v{v.version}</span>
                      {v.lts && (
                        <span className="flex items-center space-x-1 text-[10px] bg-green-500/10 text-green-400 border border-green-500/30 px-2 py-0.5 rounded-full font-medium">
                          <Tag size={10} />
                          <span>{v.lts}</span>
                        </span>
                      )}
                      {isInstalled && (
                        <span className="flex items-center space-x-1 text-[10px] bg-blue-500/10 text-blue-300 border border-blue-500/30 px-2 py-0.5 rounded-full font-medium">
                          <CheckCircle2 size={10} />
                          <span>Installed</span>
                        </span>
                      )}
                    </div>
                    {v.release_date && (
                      <div className="flex items-center space-x-1 text-xs text-gray-500 font-mono">
                        <Calendar size={11} />
                        <span>{v.release_date}</span>
                      </div>
                    )}
                  </div>

                  <button
                    onClick={() => handleQuickInstall(v)}
                    disabled={isLoading || isInstalled}
                    className="flex items-center space-x-1 px-3 py-1.5 bg-blue-600 hover:bg-blue-500 text-white text-xs font-medium rounded-md transition-colors disabled:opacity-50"
                  >
                    <Plus size={14} />
                    <span>{isInstalled ? 'Installed' : 'Install'}</span>
                  </button>
                </div>
              );
            })
          )}
        </div>
      </div>
    </Modal>
  );
};

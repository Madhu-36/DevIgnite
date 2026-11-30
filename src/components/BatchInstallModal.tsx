import React, { useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Layers, CheckCircle2, AlertTriangle, Loader2 } from 'lucide-react';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const PRESET_RUNTIMES = [
  { tool: 'node', version: '20.11.0', label: 'Node.js v20.11.0 (Active LTS)' },
  { tool: 'node', version: '18.19.0', label: 'Node.js v18.19.0 (Maintenance LTS)' },
  { tool: 'python', version: '3.12.1', label: 'Python v3.12.1 (Standalone CPython)' },
  { tool: 'python', version: '3.11.8', label: 'Python v3.11.8 (CPython)' },
  { tool: 'go', version: '1.22.0', label: 'Go v1.22.0 (Official Toolchain)' },
  { tool: 'rust', version: '1.76.0', label: 'Rust v1.76.0 (Stable toolchain)' },
];

export const BatchInstallModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [selected, setSelected] = useState<Record<string, boolean>>({});
  const [installing, setInstalling] = useState(false);
  const [result, setResult] = useState<{ installed: string[]; failed: [string, string][] } | null>(
    null
  );
  const { fetchRuntimes } = useDevIgniteStore();

  const toggleSelect = (key: string) => {
    setSelected((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const handleBatchInstall = async () => {
    const requests: [string, string][] = PRESET_RUNTIMES.filter(
      (item) => selected[`${item.tool}@${item.version}`]
    ).map((item) => [item.tool, item.version]);

    if (requests.length === 0) return;

    setInstalling(true);
    setResult(null);

    try {
      const res = await invoke<{ installed: string[]; failed: [string, string][] }>(
        'install_runtimes_batch',
        { requests }
      );
      setResult(res);
      await fetchRuntimes();
    } catch (e) {
      console.error(e);
    } finally {
      setInstalling(false);
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Batch Runtime Installer" maxWidth="max-w-lg">
      <div className="space-y-4">
        <p className="text-xs text-gray-400">
          Select multiple runtime packages to install sequentially in a single batch.
        </p>

        <div className="space-y-2 max-h-64 overflow-y-auto pr-1">
          {PRESET_RUNTIMES.map((item) => {
            const key = `${item.tool}@${item.version}`;
            const isChecked = !!selected[key];

            return (
              <label
                key={key}
                className={`flex items-center justify-between p-3 rounded-lg border cursor-pointer transition-colors ${
                  isChecked
                    ? 'bg-blue-950/40 border-blue-600 text-white'
                    : 'bg-gray-900 border-gray-800 text-gray-300 hover:border-gray-700'
                }`}
              >
                <div className="flex items-center space-x-2.5">
                  <input
                    type="checkbox"
                    checked={isChecked}
                    onChange={() => toggleSelect(key)}
                    disabled={installing}
                    className="w-4 h-4 text-blue-600 rounded bg-gray-800 border-gray-700 focus:ring-blue-500"
                  />
                  <span className="text-xs font-medium">{item.label}</span>
                </div>
                <span className="text-[10px] font-mono text-gray-500 uppercase">{item.tool}</span>
              </label>
            );
          })}
        </div>

        {result && (
          <div className="p-3 bg-gray-900 border border-gray-800 rounded-lg text-xs space-y-1">
            {result.installed.length > 0 && (
              <p className="text-green-400 flex items-center space-x-1">
                <CheckCircle2 size={13} />
                <span>Installed: {result.installed.join(', ')}</span>
              </p>
            )}
            {result.failed.length > 0 && (
              <div className="text-red-400 space-y-0.5">
                <p className="flex items-center space-x-1 font-semibold">
                  <AlertTriangle size={13} />
                  <span>Failures:</span>
                </p>
                {result.failed.map(([target, err], idx) => (
                  <p key={idx} className="ml-4 text-[11px] text-gray-400">
                    {target}: {err}
                  </p>
                ))}
              </div>
            )}
          </div>
        )}

        <div className="pt-3 border-t border-gray-700 flex justify-end space-x-3">
          <button
            onClick={onClose}
            disabled={installing}
            className="px-4 py-2 text-xs text-gray-400 hover:text-white rounded-lg transition-colors"
          >
            Cancel
          </button>
          <button
            onClick={handleBatchInstall}
            disabled={installing || Object.values(selected).filter(Boolean).length === 0}
            className="flex items-center space-x-1.5 px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white text-xs font-medium rounded-lg transition-colors disabled:opacity-50"
          >
            {installing ? (
              <>
                <Loader2 size={14} className="animate-spin" />
                <span>Installing Batch...</span>
              </>
            ) : (
              <>
                <Layers size={14} />
                <span>Install Selected</span>
              </>
            )}
          </button>
        </div>
      </div>
    </Modal>
  );
};

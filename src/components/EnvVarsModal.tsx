import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { KeyRound, Plus, Trash2, Copy, Check, Search, Edit2 } from 'lucide-react';
import { SandboxEnvVar } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const SCOPES = ['global', 'node', 'python', 'go', 'rust'];

export const EnvVarsModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [selectedScope, setSelectedScope] = useState('global');
  const [envVars, setEnvVars] = useState<SandboxEnvVar[]>([]);
  const [varKey, setVarKey] = useState('');
  const [varValue, setVarValue] = useState('');
  const [filterText, setFilterText] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const loadEnvVars = async (scope: string) => {
    setLoading(true);
    setError(null);
    try {
      const data = await invoke<SandboxEnvVar[]>('get_env_vars', { scope });
      setEnvVars(data);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      loadEnvVars(selectedScope);
    }
  }, [isOpen, selectedScope]);

  const handleAdd = async () => {
    if (!varKey.trim()) return;
    setError(null);
    try {
      await invoke('set_env_var', {
        scope: selectedScope,
        key: varKey.trim(),
        value: varValue,
      });
      setVarKey('');
      setVarValue('');
      await loadEnvVars(selectedScope);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleDelete = async (key: string) => {
    setError(null);
    try {
      await invoke('delete_env_var', { scope: selectedScope, key });
      await loadEnvVars(selectedScope);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleCopyExports = async () => {
    try {
      const dotenv = await invoke<string>('export_env_dotenv', { scope: selectedScope });
      await navigator.clipboard.writeText(dotenv);
    } catch {
      const fallback = envVars.map((v) => `${v.var_key}=${v.var_value}`).join('\n');
      await navigator.clipboard.writeText(fallback);
    }
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const visibleVars = envVars.filter(
    (v) =>
      v.var_key.toLowerCase().includes(filterText.toLowerCase()) ||
      v.var_value.toLowerCase().includes(filterText.toLowerCase())
  );

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Sandboxed Environment Variables" maxWidth="max-w-xl">
      <div className="space-y-4">
        {/* Scope Tabs */}
        <div className="flex items-center justify-between border-b border-gray-700 pb-2">
          <div className="flex space-x-1.5">
            {SCOPES.map((scope) => (
              <button
                key={scope}
                onClick={() => setSelectedScope(scope)}
                className={`px-3 py-1 rounded-lg text-xs font-medium capitalize transition-colors ${
                  selectedScope === scope
                    ? 'bg-blue-600 text-white'
                    : 'text-gray-400 hover:text-white hover:bg-gray-800'
                }`}
              >
                {scope}
              </button>
            ))}
          </div>

          {envVars.length > 0 && (
            <button
              onClick={handleCopyExports}
              className="flex items-center space-x-1 text-xs text-gray-400 hover:text-white transition-colors"
            >
              {copied ? <Check size={13} className="text-green-400" /> : <Copy size={13} />}
              <span>{copied ? 'Copied .env' : 'Export .env'}</span>
            </button>
          )}
        </div>

        {error && (
          <div className="p-2.5 bg-red-950/50 border border-red-800/60 text-red-300 text-xs rounded-lg">
            {error}
          </div>
        )}

        {/* Add / Update Variable Form */}
        <div className="flex space-x-2">
          <input
            type="text"
            value={varKey}
            onChange={(e) => setVarKey(e.target.value)}
            placeholder="KEY (e.g. NODE_ENV)"
            className="bg-gray-950 border border-gray-700 rounded-lg px-3 py-1.5 text-xs font-mono text-white focus:outline-none focus:border-blue-500 w-2/5"
          />
          <input
            type="text"
            value={varValue}
            onChange={(e) => setVarValue(e.target.value)}
            placeholder="Value"
            className="bg-gray-950 border border-gray-700 rounded-lg px-3 py-1.5 text-xs font-mono text-white focus:outline-none focus:border-blue-500 w-2/5"
          />
          <button
            onClick={handleAdd}
            disabled={!varKey.trim()}
            className="flex items-center justify-center space-x-1 px-3 py-1.5 bg-blue-600 hover:bg-blue-500 text-white text-xs font-medium rounded-lg transition-colors disabled:opacity-50 w-1/5"
          >
            <Plus size={14} />
            <span>Set</span>
          </button>
        </div>

        {envVars.length > 0 && (
          <div className="relative">
            <Search size={13} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" />
            <input
              type="text"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
              placeholder="Filter keys or values..."
              className="w-full bg-gray-950 border border-gray-800 rounded-lg pl-8 pr-3 py-1.5 text-xs text-white focus:outline-none focus:border-blue-500"
            />
          </div>
        )}

        {/* Variable List */}
        <div className="space-y-2 max-h-60 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-6 text-center text-xs text-gray-400">Loading variables...</div>
          ) : visibleVars.length === 0 ? (
            <div className="p-6 text-center text-xs text-gray-400 bg-gray-900/50 rounded-lg border border-gray-800 border-dashed">
              No sandboxed variables matching filter for "{selectedScope}".
            </div>
          ) : (
            visibleVars.map((item) => (
              <div
                key={item.id}
                className="bg-gray-900 border border-gray-800 p-2.5 rounded-lg flex items-center justify-between text-xs"
              >
                <div className="flex items-center space-x-2 min-w-0">
                  <KeyRound size={13} className="text-blue-400 shrink-0" />
                  <span className="font-mono font-semibold text-white">{item.var_key}</span>
                  <span className="text-gray-500">=</span>
                  <span className="font-mono text-gray-300 truncate">{item.var_value}</span>
                </div>
                <div className="flex items-center space-x-1 shrink-0 ml-2">
                  <button
                    onClick={() => {
                      setVarKey(item.var_key);
                      setVarValue(item.var_value);
                    }}
                    className="p-1 text-gray-400 hover:text-white hover:bg-gray-800 rounded transition-colors"
                    title="Edit variable"
                  >
                    <Edit2 size={13} />
                  </button>
                  <button
                    onClick={() => handleDelete(item.var_key)}
                    className="p-1 text-red-400 hover:text-red-300 hover:bg-red-900/30 rounded transition-colors"
                    title="Remove variable"
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    </Modal>
  );
};

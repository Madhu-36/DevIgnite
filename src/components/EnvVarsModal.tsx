import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { KeyRound, Plus, Trash2, Copy, Check } from 'lucide-react';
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

  const handleCopyExports = () => {
    const snippet = envVars.map((v) => `${v.var_key}=${v.var_value}`).join('\n');
    navigator.clipboard.writeText(snippet);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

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
              <span>{copied ? 'Copied .env' : 'Copy .env'}</span>
            </button>
          )}
        </div>

        {error && (
          <div className="p-2.5 bg-red-950/50 border border-red-800/60 text-red-300 text-xs rounded-lg">
            {error}
          </div>
        )}

        {/* Add Variable Form */}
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

        {/* Variable List */}
        <div className="space-y-2 max-h-64 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-6 text-center text-xs text-gray-400">Loading variables...</div>
          ) : envVars.length === 0 ? (
            <div className="p-6 text-center text-xs text-gray-400 bg-gray-900/50 rounded-lg border border-gray-800 border-dashed">
              No sandboxed variables defined for scope "{selectedScope}".
            </div>
          ) : (
            envVars.map((item) => (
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
                <button
                  onClick={() => handleDelete(item.var_key)}
                  className="p-1 text-red-400 hover:text-red-300 hover:bg-red-900/30 rounded transition-colors shrink-0 ml-2"
                  title="Remove variable"
                >
                  <Trash2 size={13} />
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </Modal>
  );
};

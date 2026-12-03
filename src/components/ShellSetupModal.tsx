import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Terminal, Copy, Check, AlertTriangle, CheckCircle2 } from 'lucide-react';
import { PathStatus } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const SHELLS = [
  { id: 'powershell', label: 'PowerShell' },
  { id: 'bash', label: 'Bash' },
  { id: 'zsh', label: 'Zsh' },
  { id: 'fish', label: 'Fish' },
];

export const ShellSetupModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [selectedShell, setSelectedShell] = useState('powershell');
  const [script, setScript] = useState('');
  const [pathStatus, setPathStatus] = useState<PathStatus | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (isOpen) {
      invoke<PathStatus>('get_system_path_status')
        .then((res) => setPathStatus(res))
        .catch((e) => console.error(e));
    }
  }, [isOpen]);

  useEffect(() => {
    if (isOpen) {
      invoke<string>('get_shell_init_script', { shell: selectedShell })
        .then((res) => setScript(res))
        .catch((e) => console.error(e));
    }
  }, [isOpen, selectedShell]);

  const handleCopy = () => {
    navigator.clipboard.writeText(script);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Shell Integration & PATH Inspector" maxWidth="max-w-2xl">
      <div className="space-y-4">
        {pathStatus && (
          <div className="space-y-2">
            <div
              className={`p-3 rounded-lg border text-xs flex items-center justify-between ${
                pathStatus.devignite_in_path
                  ? 'bg-green-950/40 border-green-800/60 text-green-300'
                  : 'bg-yellow-950/40 border-yellow-800/60 text-yellow-300'
              }`}
            >
              <div className="flex items-center space-x-2">
                {pathStatus.devignite_in_path ? (
                  <CheckCircle2 size={16} />
                ) : (
                  <AlertTriangle size={16} />
                )}
                <span>
                  {pathStatus.devignite_in_path
                    ? '~/.devignite/bin is active in your system PATH.'
                    : '~/.devignite/bin is not currently detected in your active shell PATH.'}
                </span>
              </div>
              <span className="font-mono text-[11px]">{pathStatus.path_entries.length} entries</span>
            </div>

            {pathStatus.potential_collisions.length > 0 && (
              <div className="p-3 bg-orange-950/40 border border-orange-800/60 rounded-lg text-xs space-y-1">
                <p className="text-orange-400 font-semibold flex items-center space-x-1.5">
                  <AlertTriangle size={14} />
                  <span>Potential Global PATH Collisions Detected</span>
                </p>
                <ul className="list-disc list-inside text-gray-300 font-mono text-[11px]">
                  {pathStatus.potential_collisions.map((entry, idx) => (
                    <li key={idx} className="truncate">
                      {entry}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        )}

        <div className="space-y-2">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-1.5 text-xs text-gray-300 font-medium">
              <Terminal size={14} className="text-blue-400" />
              <span>Shell Initialization Script</span>
            </div>
            <div className="flex space-x-1">
              {SHELLS.map((sh) => (
                <button
                  key={sh.id}
                  onClick={() => setSelectedShell(sh.id)}
                  className={`px-2.5 py-1 rounded text-xs font-medium transition-colors ${
                    selectedShell === sh.id
                      ? 'bg-blue-600 text-white'
                      : 'text-gray-400 hover:text-white bg-gray-900 hover:bg-gray-800'
                  }`}
                >
                  {sh.label}
                </button>
              ))}
            </div>
          </div>

          <div className="relative">
            <pre className="p-3 bg-gray-950 border border-gray-800 rounded-lg text-xs font-mono text-green-300 overflow-x-auto max-h-48">
              {script || '# Loading shell initialization script...'}
            </pre>
            <button
              onClick={handleCopy}
              disabled={!script}
              className="absolute top-2 right-2 flex items-center space-x-1 px-2 py-1 bg-gray-800 hover:bg-gray-700 text-gray-200 rounded text-[11px] border border-gray-700 transition-colors disabled:opacity-50"
            >
              {copied ? <Check size={12} className="text-green-400" /> : <Copy size={12} />}
              <span>{copied ? 'Copied' : 'Copy'}</span>
            </button>
          </div>
        </div>
      </div>
    </Modal>
  );
};

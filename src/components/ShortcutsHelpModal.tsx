import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Keyboard, Terminal, Cpu } from 'lucide-react';
import { SystemInfo } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const SHORTCUTS = [
  { keys: 'Ctrl + R', desc: 'Refresh installed runtimes list' },
  { keys: 'Ctrl + ,', desc: 'Open DevIgnite Preferences & Settings' },
  { keys: 'Ctrl + Shift + D', desc: 'Re-run DevIgnite Doctor diagnostics' },
  { keys: 'Shift + ?', desc: 'Open Shortcuts & CLI quick reference' },
  { keys: 'Esc', desc: 'Close active dialog modal' },
];

const CLI_EXAMPLES = [
  { cmd: 'devignite list', desc: 'List installed runtimes & active targets' },
  { cmd: 'devignite use node 20.11.0', desc: 'Switch active Node.js symlink instantly' },
  { cmd: 'devignite pin python 3.12.1', desc: 'Pin default Python runtime version' },
  { cmd: 'devignite doctor', desc: 'Run PATH & symlink diagnostics in terminal' },
  { cmd: 'devignite env global', desc: 'Inspect sandboxed environment variables' },
  { cmd: 'devignite cache-clear', desc: 'Flush downloaded runtime archives' },
];

export const ShortcutsHelpModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [sysInfo, setSysInfo] = useState<SystemInfo | null>(null);

  useEffect(() => {
    if (isOpen) {
      invoke<SystemInfo>('get_system_info')
        .then((info) => setSysInfo(info))
        .catch(() => {});
    }
  }, [isOpen]);

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Keyboard Shortcuts & Quick Reference" maxWidth="max-w-xl">
      <div className="space-y-5">
        {sysInfo && (
          <div className="bg-gray-900 border border-gray-800 rounded-lg p-3 text-xs space-y-1">
            <div className="flex items-center space-x-2 text-blue-400 font-semibold">
              <Cpu size={14} />
              <span>
                Environment: {sysInfo.os} ({sysInfo.arch}) • v{sysInfo.app_version}
              </span>
            </div>
            <p className="text-[11px] font-mono text-gray-400 truncate" title={sysInfo.devignite_root}>
              Root: {sysInfo.devignite_root}
            </p>
            <p className="text-[11px] font-mono text-gray-400 truncate" title={sysInfo.bin_dir}>
              Bin PATH: {sysInfo.bin_dir}
            </p>
          </div>
        )}

        <div className="space-y-2">
          <div className="flex items-center space-x-2 text-xs font-semibold text-gray-300 uppercase tracking-wider">
            <Keyboard size={14} className="text-blue-400" />
            <span>Desktop Shortcuts</span>
          </div>
          <div className="space-y-1.5">
            {SHORTCUTS.map((item) => (
              <div
                key={item.keys}
                className="flex items-center justify-between bg-gray-900/60 border border-gray-800 px-3 py-2 rounded-lg text-xs"
              >
                <span className="text-gray-300">{item.desc}</span>
                <kbd className="px-2 py-0.5 bg-gray-800 border border-gray-700 rounded font-mono text-[11px] text-gray-200">
                  {item.keys}
                </kbd>
              </div>
            ))}
          </div>
        </div>

        <div className="space-y-2">
          <div className="flex items-center space-x-2 text-xs font-semibold text-gray-300 uppercase tracking-wider">
            <Terminal size={14} className="text-emerald-400" />
            <span>Headless CLI Commands</span>
          </div>
          <div className="space-y-1.5">
            {CLI_EXAMPLES.map((item) => (
              <div
                key={item.cmd}
                className="flex items-center justify-between bg-gray-950 border border-gray-800 px-3 py-2 rounded-lg text-xs gap-2"
              >
                <code className="font-mono text-emerald-300 text-[11px] shrink-0">{item.cmd}</code>
                <span className="text-gray-400 text-right truncate">{item.desc}</span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </Modal>
  );
};

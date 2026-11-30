import React, { useState } from 'react';
import { Terminal, ShieldCheck, Zap, Sparkles, Copy, Check } from 'lucide-react';

interface Props {
  onOpenBrowse?: () => void;
}

export const QuickStartGuide: React.FC<Props> = ({ onOpenBrowse }) => {
  const [copied, setCopied] = useState(false);

  const copyVerifyCommand = () => {
    navigator.clipboard.writeText('node -v && python --version && go version');
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };
  return (
    <div className="bg-gray-900/60 border border-gray-800 rounded-xl p-5 space-y-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center space-x-2 text-white font-semibold text-sm">
          <Sparkles size={16} className="text-yellow-400" />
          <span>Quick Start Guide</span>
        </div>
        {onOpenBrowse && (
          <button
            onClick={onOpenBrowse}
            className="text-xs text-blue-400 hover:text-blue-300 font-medium transition-colors"
          >
            Browse Remote Catalog →
          </button>
        )}
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
        <div className="bg-gray-950 p-3 rounded-lg border border-gray-800 space-y-1">
          <div className="flex items-center space-x-1.5 text-blue-400 font-medium">
            <Zap size={14} />
            <span>1. Install</span>
          </div>
          <p className="text-gray-400 leading-relaxed">
            Select a language and version above or choose from the verified remote catalog.
          </p>
        </div>

        <div className="bg-gray-950 p-3 rounded-lg border border-gray-800 space-y-1">
          <div className="flex items-center space-x-1.5 text-green-400 font-medium">
            <ShieldCheck size={14} />
            <span>2. Zero-Pollution</span>
          </div>
          <p className="text-gray-400 leading-relaxed">
            Runtimes stay isolated in <code className="text-gray-300">~/.devignite/runtimes</code> without polluting PATH.
          </p>
        </div>

        <div className="bg-gray-950 p-3 rounded-lg border border-gray-800 space-y-1">
          <div className="flex items-center space-x-1.5 text-purple-400 font-medium">
            <Terminal size={14} />
            <span>3. Switch & Run</span>
          </div>
          <p className="text-gray-400 leading-relaxed">
            Click activate to route symlinks instantly into your active terminal sessions.
          </p>
        </div>
      </div>

      <div className="bg-gray-950 p-2.5 rounded-lg border border-gray-800 flex items-center justify-between text-xs">
        <div className="flex items-center space-x-2 text-gray-400 font-mono text-[11px]">
          <span className="text-gray-500">$</span>
          <span>node -v && python --version && go version</span>
        </div>
        <button
          onClick={copyVerifyCommand}
          className="flex items-center space-x-1 text-gray-400 hover:text-white transition-colors"
          title="Copy command"
        >
          {copied ? <Check size={13} className="text-green-400" /> : <Copy size={13} />}
          <span className="text-[11px]">{copied ? 'Copied' : 'Copy'}</span>
        </button>
      </div>
    </div>
  );
};

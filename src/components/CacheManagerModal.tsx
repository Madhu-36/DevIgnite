import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Archive, Trash2, RefreshCw, ShieldCheck, Copy, Check } from 'lucide-react';
import { CacheEntry } from '../types';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

interface CacheHashResult {
  filename: string;
  sha256: string;
  preview_entries: string[];
}

export const CacheManagerModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const { clearCache } = useDevIgniteStore();
  const [entries, setEntries] = useState<CacheEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [hashInfo, setHashInfo] = useState<Record<string, CacheHashResult>>({});
  const [verifying, setVerifying] = useState<string | null>(null);
  const [copiedHash, setCopiedHash] = useState<string | null>(null);

  const loadEntries = async () => {
    setLoading(true);
    try {
      const data = await invoke<CacheEntry[]>('list_cache_entries');
      setEntries(data);
    } catch (e) {
      console.error('Failed to load cache entries:', e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      loadEntries();
    }
  }, [isOpen]);

  const handleVerifyHash = async (filename: string) => {
    setVerifying(filename);
    try {
      const res = await invoke<CacheHashResult>('verify_cache_entry_sha256', { filename });
      setHashInfo((prev) => ({ ...prev, [filename]: res }));
    } catch (e) {
      console.error('Failed to verify archive hash:', e);
    } finally {
      setVerifying(null);
    }
  };

  const handleCopySha = async (filename: string, sha256: string) => {
    await navigator.clipboard.writeText(sha256);
    setCopiedHash(filename);
    setTimeout(() => setCopiedHash(null), 2000);
  };

  const handleDeleteOne = async (filename: string) => {
    try {
      await invoke('delete_cache_entry', { filename });
      await loadEntries();
    } catch (e) {
      console.error('Failed to delete cache entry:', e);
    }
  };

  const handleClearAll = async () => {
    await clearCache();
    setHashInfo({});
    await loadEntries();
  };

  const formatBytes = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
  };

  const totalSize = entries.reduce((sum, item) => sum + item.size_bytes, 0);

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Download Archive Cache" maxWidth="max-w-lg">
      <div className="space-y-4">
        <div className="flex items-center justify-between text-xs text-gray-400">
          <span>
            {entries.length} archive(s) • Total {formatBytes(totalSize)}
          </span>
          <div className="flex items-center space-x-2">
            <button
              onClick={loadEntries}
              disabled={loading}
              className="flex items-center space-x-1 px-2.5 py-1 bg-gray-700 hover:bg-gray-600 text-white rounded transition-colors disabled:opacity-50"
            >
              <RefreshCw size={12} className={loading ? 'animate-spin' : ''} />
              <span>Refresh</span>
            </button>
            {entries.length > 0 && (
              <button
                onClick={handleClearAll}
                className="flex items-center space-x-1 px-2.5 py-1 bg-red-600/20 hover:bg-red-600/30 text-red-400 border border-red-700/50 rounded transition-colors"
              >
                <Trash2 size={12} />
                <span>Clear All</span>
              </button>
            )}
          </div>
        </div>

        <div className="space-y-2 max-h-72 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-6 text-center text-xs text-gray-400">Scanning cache directory...</div>
          ) : entries.length === 0 ? (
            <div className="p-8 text-center text-xs text-gray-400 bg-gray-900/40 rounded-lg border border-gray-800 border-dashed">
              Archive cache directory (~/.devignite/cache/) is empty.
            </div>
          ) : (
            entries.map((entry) => {
              const verified = hashInfo[entry.filename];
              return (
                <div
                  key={entry.filename}
                  className="bg-gray-900 border border-gray-800 p-3 rounded-lg space-y-2 text-xs"
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center space-x-2.5 min-w-0">
                      <Archive size={15} className="text-amber-400 shrink-0" />
                      <div className="min-w-0">
                        <p className="font-mono font-medium text-white truncate">{entry.filename}</p>
                        <p className="text-[11px] text-gray-500 font-mono">{formatBytes(entry.size_bytes)}</p>
                      </div>
                    </div>
                    <div className="flex items-center space-x-1 shrink-0 ml-2">
                      <button
                        onClick={() => handleVerifyHash(entry.filename)}
                        disabled={verifying === entry.filename}
                        className="p-1.5 text-emerald-400 hover:text-emerald-300 hover:bg-emerald-900/30 rounded transition-colors disabled:opacity-50"
                        title="Compute SHA-256 and inspect contents"
                      >
                        <ShieldCheck
                          size={14}
                          className={verifying === entry.filename ? 'animate-pulse' : ''}
                        />
                      </button>
                      <button
                        onClick={() => handleDeleteOne(entry.filename)}
                        className="p-1.5 text-red-400 hover:text-red-300 hover:bg-red-900/30 rounded transition-colors"
                        title="Delete archive"
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </div>

                  {verified && (
                    <div className="bg-gray-950 border border-gray-800 rounded p-2 text-[11px] font-mono space-y-1">
                      <div className="flex items-center justify-between text-emerald-300">
                        <span className="truncate">SHA-256: {verified.sha256}</span>
                        <button
                          onClick={() => handleCopySha(entry.filename, verified.sha256)}
                          className="ml-2 text-gray-400 hover:text-white shrink-0"
                          title="Copy SHA-256"
                        >
                          {copiedHash === entry.filename ? <Check size={12} /> : <Copy size={12} />}
                        </button>
                      </div>
                      {verified.preview_entries.length > 0 && (
                        <p className="text-gray-500 truncate">
                          Entries: {verified.preview_entries.join(', ')}
                        </p>
                      )}
                    </div>
                  )}
                </div>
              );
            })
          )}
        </div>
      </div>
    </Modal>
  );
};

import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Camera, GitCompare, Trash2, Copy, Check, Plus } from 'lucide-react';
import { SavedSnapshotSummary, SnapshotDiff, WorkspaceSnapshot } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

export const SnapshotsModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [snapshots, setSnapshots] = useState<SavedSnapshotSummary[]>([]);
  const [snapshotName, setSnapshotName] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [activeDiff, setActiveDiff] = useState<{ name: string; diff: SnapshotDiff } | null>(null);
  const [copiedName, setCopiedName] = useState<string | null>(null);

  const loadSnapshots = async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await invoke<SavedSnapshotSummary[]>('list_workspace_snapshots_cmd');
      setSnapshots(list);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      loadSnapshots();
    }
  }, [isOpen]);

  const handleCreate = async () => {
    if (!snapshotName.trim()) return;
    setError(null);
    try {
      await invoke<WorkspaceSnapshot>('save_workspace_snapshot_cmd', {
        name: snapshotName.trim(),
      });
      setSnapshotName('');
      await loadSnapshots();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleDiff = async (name: string) => {
    setError(null);
    try {
      const diff = await invoke<SnapshotDiff>('diff_workspace_snapshot_cmd', { name });
      setActiveDiff({ name, diff });
    } catch (e) {
      setError(String(e));
    }
  };

  const handleCopyJson = async (name: string) => {
    try {
      const snap = await invoke<WorkspaceSnapshot>('load_workspace_snapshot_cmd', { name });
      await navigator.clipboard.writeText(JSON.stringify(snap, null, 2));
      setCopiedName(name);
      setTimeout(() => setCopiedName(null), 2000);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleDelete = async (name: string) => {
    try {
      await invoke('delete_workspace_snapshot_cmd', { name });
      if (activeDiff?.name === name) {
        setActiveDiff(null);
      }
      await loadSnapshots();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Workspace Lockfile Snapshots" maxWidth="max-w-xl">
      <div className="space-y-4">
        <p className="text-xs text-gray-400">
          Capture active runtime versions and global sandbox variables into named lockfile snapshots to compare drift later.
        </p>

        {error && (
          <div className="p-2.5 bg-red-950/50 border border-red-800/60 text-red-300 text-xs rounded-lg">
            {error}
          </div>
        )}

        <div className="flex space-x-2">
          <input
            type="text"
            value={snapshotName}
            onChange={(e) => setSnapshotName(e.target.value)}
            placeholder="Snapshot name (e.g. prod-release-v1)"
            className="flex-1 bg-gray-950 border border-gray-700 rounded-lg px-3 py-1.5 text-xs text-white focus:outline-none focus:border-blue-500"
          />
          <button
            onClick={handleCreate}
            disabled={!snapshotName.trim() || loading}
            className="flex items-center space-x-1.5 px-3 py-1.5 bg-blue-600 hover:bg-blue-500 text-white text-xs font-medium rounded-lg transition-colors disabled:opacity-50"
          >
            <Plus size={14} />
            <span>Capture Snapshot</span>
          </button>
        </div>

        <div className="space-y-2 max-h-56 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-6 text-center text-xs text-gray-400">Loading snapshots...</div>
          ) : snapshots.length === 0 ? (
            <div className="p-6 text-center text-xs text-gray-400 bg-gray-900/40 rounded-lg border border-gray-800 border-dashed">
              No snapshots captured yet.
            </div>
          ) : (
            snapshots.map((item) => (
              <div
                key={item.id}
                className="bg-gray-900 border border-gray-800 p-3 rounded-lg flex items-center justify-between text-xs"
              >
                <div className="flex items-center space-x-2.5 min-w-0">
                  <Camera size={15} className="text-blue-400 shrink-0" />
                  <div className="min-w-0">
                    <p className="font-semibold text-white truncate">{item.name}</p>
                    <p className="text-[11px] text-gray-500 font-mono">
                      {item.runtime_count} active tool(s) • {new Date(item.created_at).toLocaleDateString()}
                    </p>
                  </div>
                </div>

                <div className="flex items-center space-x-1.5 shrink-0 ml-2">
                  <button
                    onClick={() => handleDiff(item.name)}
                    className="flex items-center space-x-1 px-2 py-1 bg-gray-800 hover:bg-gray-700 text-blue-300 rounded border border-gray-700 transition-colors"
                    title="Compare against current active runtimes"
                  >
                    <GitCompare size={12} />
                    <span>Diff</span>
                  </button>
                  <button
                    onClick={() => handleCopyJson(item.name)}
                    className="p-1.5 text-gray-400 hover:text-white hover:bg-gray-800 rounded transition-colors"
                    title="Copy snapshot JSON"
                  >
                    {copiedName === item.name ? (
                      <Check size={13} className="text-green-400" />
                    ) : (
                      <Copy size={13} />
                    )}
                  </button>
                  <button
                    onClick={() => handleDelete(item.name)}
                    className="p-1.5 text-red-400 hover:text-red-300 hover:bg-red-900/30 rounded transition-colors"
                    title="Delete snapshot"
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>

        {activeDiff && (
          <div className="bg-gray-950 border border-gray-800 rounded-lg p-3 space-y-2 text-xs">
            <div className="flex items-center justify-between">
              <span className="font-semibold text-gray-200">
                Diff: {activeDiff.name} vs Active Environment
              </span>
              <span
                className={`text-[10px] px-2 py-0.5 rounded-full font-mono ${
                  activeDiff.diff.is_in_sync
                    ? 'bg-green-500/20 text-green-400'
                    : 'bg-yellow-500/20 text-yellow-300'
                }`}
              >
                {activeDiff.diff.is_in_sync ? 'In Sync' : 'Drift Detected'}
              </span>
            </div>

            {activeDiff.diff.changes.length === 0 ? (
              <p className="text-gray-400 text-[11px]">No runtimes present in either snapshot or environment.</p>
            ) : (
              <div className="space-y-1">
                {activeDiff.diff.changes.map((c) => (
                  <div
                    key={c.tool_name}
                    className="flex items-center justify-between px-2 py-1 bg-gray-900 rounded font-mono text-[11px]"
                  >
                    <span className="capitalize text-white">{c.tool_name}</span>
                    <span className="text-gray-400">
                      {c.snapshot_version ?? '—'} → {c.current_version ?? '—'} ({c.status})
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </div>
    </Modal>
  );
};

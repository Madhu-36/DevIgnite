import React, { useEffect, useState } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { ClipboardList, RefreshCw, Clock, Search } from 'lucide-react';
import { ActivityLogEntry } from '../types';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const ACTION_COLORS: Record<string, string> = {
  INSTALL: 'bg-green-500/10 text-green-400 border-green-500/30',
  SWITCH: 'bg-blue-500/10 text-blue-400 border-blue-500/30',
  PIN: 'bg-amber-500/10 text-amber-400 border-amber-500/30',
  UNPIN: 'bg-gray-500/10 text-gray-300 border-gray-500/30',
  UNINSTALL: 'bg-red-500/10 text-red-400 border-red-500/30',
};

export const ActivityLogModal: React.FC<Props> = ({ isOpen, onClose }) => {
  const [logs, setLogs] = useState<ActivityLogEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [filter, setFilter] = useState('');

  const fetchLogs = async () => {
    setLoading(true);
    try {
      const data = await invoke<ActivityLogEntry[]>('get_activity_logs', { limit: 50 });
      setLogs(data);
    } catch (e) {
      console.error('Failed to fetch activity logs:', e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      fetchLogs();
    }
  }, [isOpen]);

  const filteredLogs = logs.filter(
    (entry) =>
      entry.action.toLowerCase().includes(filter.toLowerCase()) ||
      entry.target.toLowerCase().includes(filter.toLowerCase()) ||
      entry.details.toLowerCase().includes(filter.toLowerCase())
  );

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Runtime Activity Audit Trail" maxWidth="max-w-xl">
      <div className="space-y-4">
        <div className="flex items-center space-x-2">
          <div className="relative flex-1">
            <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" />
            <input
              type="text"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter logs by action, tool, or version..."
              className="w-full bg-gray-950 border border-gray-700 rounded-lg pl-8 pr-3 py-1.5 text-xs text-white focus:outline-none focus:border-blue-500"
            />
          </div>
          <button
            onClick={fetchLogs}
            disabled={loading}
            className="flex items-center space-x-1 px-3 py-1.5 bg-gray-700 hover:bg-gray-600 text-xs text-white rounded-lg transition-colors disabled:opacity-50"
          >
            <RefreshCw size={13} className={loading ? 'animate-spin' : ''} />
            <span>Refresh</span>
          </button>
        </div>

        <div className="space-y-2 max-h-80 overflow-y-auto pr-1">
          {loading ? (
            <div className="p-8 text-center text-xs text-gray-400">Loading activity logs...</div>
          ) : filteredLogs.length === 0 ? (
            <div className="p-8 text-center text-xs text-gray-400 bg-gray-900/40 rounded-lg border border-gray-800 border-dashed flex flex-col items-center space-y-2">
              <ClipboardList size={20} className="text-gray-500" />
              <span>No matching activity records found.</span>
            </div>
          ) : (
            filteredLogs.map((entry) => {
              const badge =
                ACTION_COLORS[entry.action.toUpperCase()] ||
                'bg-blue-500/10 text-blue-300 border-blue-500/30';

              return (
                <div
                  key={entry.id}
                  className="bg-gray-900 border border-gray-800 p-3 rounded-lg flex items-start justify-between text-xs"
                >
                  <div className="space-y-1">
                    <div className="flex items-center space-x-2">
                      <span className={`text-[10px] px-2 py-0.5 rounded-full border font-mono font-semibold ${badge}`}>
                        {entry.action}
                      </span>
                      <span className="font-mono font-semibold text-white">{entry.target}</span>
                    </div>
                    {entry.details && <p className="text-[11px] text-gray-400">{entry.details}</p>}
                  </div>

                  <span className="text-[10px] text-gray-500 font-mono flex items-center space-x-1 shrink-0 ml-3">
                    <Clock size={10} />
                    <span>{new Date(entry.created_at).toLocaleString()}</span>
                  </span>
                </div>
              );
            })
          )}
        </div>
      </div>
    </Modal>
  );
};

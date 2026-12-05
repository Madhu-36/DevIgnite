import React, { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { DownloadCloud } from 'lucide-react';
import { DownloadProgress } from '../types';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

export const DownloadProgressBar: React.FC = () => {
  const isLoading = useDevIgniteStore((state) => state.isLoading);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    listen<DownloadProgress>('download-progress', (event) => {
      setProgress(event.payload);
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, []);

  useEffect(() => {
    if (!isLoading) {
      const timer = setTimeout(() => setProgress(null), 1500);
      return () => clearTimeout(timer);
    }
  }, [isLoading]);

  if (!progress) return null;

  const pct = Math.min(100, Math.max(0, Math.round(progress.percentage)));
  const formatMb = (bytes: number) => `${(bytes / (1024 * 1024)).toFixed(1)} MB`;

  return (
    <div className="bg-blue-950/40 border border-blue-800/60 p-3 rounded-xl space-y-2 animate-fadeIn">
      <div className="flex items-center justify-between text-xs">
        <div className="flex items-center space-x-2 text-blue-300 font-medium">
          <DownloadCloud size={15} className="animate-bounce" />
          <span>
            Downloading {progress.tool_name} v{progress.version}...
          </span>
        </div>
        <span className="font-mono text-blue-200">
          {formatMb(progress.downloaded_bytes)}
          {progress.total_bytes ? ` / ${formatMb(progress.total_bytes)}` : ''} ({pct}%)
        </span>
      </div>

      <div className="w-full h-2 bg-gray-900 rounded-full overflow-hidden">
        <div
          className="bg-blue-500 h-full transition-all duration-150"
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
};

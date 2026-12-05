import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { FolderGit2, Check, FileCode, Play, Sparkles, RefreshCw } from 'lucide-react';
import { ProjectConfig } from '../types';
import { useDevIgniteStore } from '../store/useDevIgniteStore';

export const ProjectProfileCard: React.FC = () => {
  const [config, setConfig] = useState<ProjectConfig | null>(null);
  const [loading, setLoading] = useState(false);
  const [applied, setApplied] = useState(false);
  const { switchVersion, runtimes } = useDevIgniteStore();

  const fetchConfig = async () => {
    setLoading(true);
    try {
      const cfg = await invoke<ProjectConfig | null>('get_project_env_config');
      setConfig(cfg);
    } catch (e) {
      console.error('Error fetching project config', e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchConfig();
  }, []);

  const handleGenerate = async () => {
    try {
      await invoke('generate_project_rc', { projectName: 'current-workspace' });
      await fetchConfig();
    } catch (e) {
      console.error('Error generating rc file', e);
    }
  };

  const handleApplyAll = async () => {
    if (!config) return;
    setApplied(true);
    for (const [tool, ver] of Object.entries(config.runtimes)) {
      try {
        await switchVersion(tool, ver);
      } catch (err) {
        console.error(`Failed to activate ${tool} v${ver}`, err);
      }
    }
    setTimeout(() => setApplied(false), 3000);
  };

  if (loading) return null;

  return (
    <div className="bg-gray-900 border border-gray-800 p-4 rounded-xl space-y-3">
      <div className="flex items-center justify-between">
        <div className="flex items-center space-x-2 text-white font-medium text-xs">
          <FolderGit2 size={16} className="text-blue-400" />
          <span>Project Environment (.devigniterc / .tool-versions)</span>
        </div>
        <div className="flex items-center space-x-2">
          {config && (
            <span className="text-[11px] font-mono text-gray-400">
              {config.name || 'Workspace Profile'}
            </span>
          )}
          <button
            onClick={fetchConfig}
            className="text-gray-400 hover:text-white p-1 rounded hover:bg-gray-800 transition-colors"
            title="Reload workspace profile"
          >
            <RefreshCw size={12} />
          </button>
        </div>
      </div>

      {config ? (
        <div className="space-y-3">
          <div className="grid grid-cols-2 gap-2">
            {Object.entries(config.runtimes).map(([tool, reqVersion]) => {
              const active = runtimes.some(
                (r) => r.tool_name.toLowerCase() === tool.toLowerCase() && r.version === reqVersion && r.is_active
              );
              return (
                <div
                  key={tool}
                  className="bg-gray-950 p-2.5 rounded-lg border border-gray-800 flex items-center justify-between text-xs"
                >
                  <div>
                    <span className="text-gray-400 capitalize">{tool}</span>
                    <p className="font-semibold text-white font-mono">v{reqVersion}</p>
                  </div>
                  {active ? (
                    <span className="text-[10px] bg-green-500/20 text-green-400 px-2 py-0.5 rounded-full font-medium">
                      Matched
                    </span>
                  ) : (
                    <span className="text-[10px] bg-yellow-500/20 text-yellow-400 px-2 py-0.5 rounded-full font-medium">
                      Inactive
                    </span>
                  )}
                </div>
              );
            })}
          </div>

          <button
            onClick={handleApplyAll}
            disabled={applied}
            className="w-full flex items-center justify-center space-x-2 px-3 py-1.5 bg-blue-600 hover:bg-blue-500 text-white rounded-lg text-xs font-medium transition-colors disabled:opacity-50"
          >
            {applied ? <Check size={14} /> : <Play size={14} />}
            <span>{applied ? 'Environment Activated!' : 'Apply Project Runtimes'}</span>
          </button>
        </div>
      ) : (
        <div className="flex items-center justify-between bg-gray-950 p-3 rounded-lg border border-gray-800">
          <div className="flex items-center space-x-2 text-xs text-gray-400">
            <FileCode size={15} />
            <span>No .devigniterc found in project root</span>
          </div>
          <button
            onClick={handleGenerate}
            className="flex items-center space-x-1 text-xs text-blue-400 hover:text-blue-300 font-medium"
          >
            <Sparkles size={13} />
            <span>Generate .devigniterc</span>
          </button>
        </div>
      )}
    </div>
  );
};

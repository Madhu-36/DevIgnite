import React, { useState, useEffect } from 'react';
import { Modal } from './Modal';
import { invoke } from '@tauri-apps/api/core';
import { Trash2, Download, Save, Wifi, CheckCircle2, AlertCircle, Sun, Moon } from 'lucide-react';
import { useDevIgniteStore } from '../store/useDevIgniteStore';
import { ConnectionTestResult } from '../types';

interface SettingsModalProps {
  isOpen: boolean;
  onClose: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({ isOpen, onClose }) => {
  const { clearCache, theme, toggleTheme } = useDevIgniteStore();
  const [autoDoctor, setAutoDoctor] = useState(true);
  const [strictChecksum, setStrictChecksum] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const [exportedJson, setExportedJson] = useState<string | null>(null);

  const [testingNetwork, setTestingNetwork] = useState(false);
  const [networkStatus, setNetworkStatus] = useState<ConnectionTestResult | null>(null);

  const [importJson, setImportJson] = useState('');
  const [importing, setImporting] = useState(false);
  const [importSuccess, setImportSuccess] = useState<string | null>(null);

  const [toolVersionsText, setToolVersionsText] = useState('');
  const [toolVersionsMsg, setToolVersionsMsg] = useState<string | null>(null);

  const handleImportToolVersions = async () => {
    if (!toolVersionsText.trim()) return;
    setToolVersionsMsg(null);
    try {
      await invoke('import_tool_versions', { content: toolVersionsText, writeRc: true });
      setToolVersionsMsg('Imported .tool-versions and saved .devigniterc.json!');
      setToolVersionsText('');
    } catch (e) {
      setToolVersionsMsg(`Import failed: ${String(e)}`);
    }
  };

  const handleImport = async () => {
    if (!importJson.trim()) return;
    setImporting(true);
    setImportSuccess(null);
    try {
      await invoke('import_runtimes_config', { jsonManifest: importJson });
      setImportSuccess('Manifest runtimes imported successfully!');
      setImportJson('');
      useDevIgniteStore.getState().fetchRuntimes();
    } catch (e) {
      console.error(e);
      setImportSuccess('Import failed. Please check JSON format.');
    } finally {
      setImporting(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      invoke<string>('get_system_config', { key: 'auto_doctor' })
        .then((val) => setAutoDoctor(val !== 'false'))
        .catch(() => {});
      invoke<string>('get_system_config', { key: 'strict_checksum' })
        .then((val) => setStrictChecksum(val !== 'false'))
        .catch(() => {});
    }
  }, [isOpen]);

  const testConnection = async () => {
    setTestingNetwork(true);
    setNetworkStatus(null);
    try {
      const res = await invoke<ConnectionTestResult>('test_network_connection', {
        url: 'https://nodejs.org',
      });
      setNetworkStatus(res);
    } catch {
      setNetworkStatus({ url: 'https://nodejs.org', reachable: false, status_code: null, latency_ms: 0 });
    } finally {
      setTestingNetwork(false);
    }
  };

  const handleSave = async () => {
    setIsSaving(true);
    try {
      await invoke('set_system_config', { key: 'auto_doctor', value: String(autoDoctor) });
      await invoke('set_system_config', { key: 'strict_checksum', value: String(strictChecksum) });
      onClose();
    } catch (e) {
      console.error('Failed to save config:', e);
    } finally {
      setIsSaving(false);
    }
  };

  const handleExport = async () => {
    try {
      const data = await invoke<string>('export_runtimes_config');
      setExportedJson(data);
    } catch (e) {
      console.error('Failed to export config:', e);
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="DevIgnite Preferences & Settings" maxWidth="max-w-lg">
      <div className="space-y-6">
        <div className="space-y-4">
          <div className="flex items-center justify-between p-3 bg-gray-900/60 rounded-lg border border-gray-700">
            <div>
              <p className="text-sm font-medium text-white">Interface Theme</p>
              <p className="text-xs text-gray-400">Switch between Dark and Light dashboard theme</p>
            </div>
            <button
              onClick={toggleTheme}
              className="flex items-center space-x-1.5 px-3 py-1.5 bg-gray-800 hover:bg-gray-700 text-xs font-medium text-gray-200 rounded-lg border border-gray-700 transition-colors"
            >
              {theme === 'dark' ? <Moon size={14} className="text-blue-400" /> : <Sun size={14} className="text-amber-400" />}
              <span className="capitalize">{theme} Mode</span>
            </button>
          </div>

          <label className="flex items-center justify-between p-3 bg-gray-900/60 rounded-lg border border-gray-700 cursor-pointer">
            <div>
              <p className="text-sm font-medium text-white">Auto-Run Health Doctor</p>
              <p className="text-xs text-gray-400">Run diagnostics automatically when launching the dashboard</p>
            </div>
            <input
              type="checkbox"
              checked={autoDoctor}
              onChange={(e) => setAutoDoctor(e.target.checked)}
              className="w-4 h-4 text-blue-600 rounded bg-gray-700 border-gray-600 focus:ring-blue-500"
            />
          </label>

          <label className="flex items-center justify-between p-3 bg-gray-900/60 rounded-lg border border-gray-700 cursor-pointer">
            <div>
              <p className="text-sm font-medium text-white">Strict SHA-256 Verification</p>
              <p className="text-xs text-gray-400">Reject downloads if expected checksum is missing or mismatched</p>
            </div>
            <input
              type="checkbox"
              checked={strictChecksum}
              onChange={(e) => setStrictChecksum(e.target.checked)}
              className="w-4 h-4 text-blue-600 rounded bg-gray-700 border-gray-600 focus:ring-blue-500"
            />
          </label>

          {/* Network & Mirror Diagnostics */}
          <div className="p-3 bg-gray-900/60 rounded-lg border border-gray-700 space-y-2">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-white flex items-center space-x-1.5">
                  <Wifi size={14} className="text-blue-400" />
                  <span>Network Download Diagnostics</span>
                </p>
                <p className="text-xs text-gray-400">Verify upstream release server reachability</p>
              </div>
              <button
                onClick={testConnection}
                disabled={testingNetwork}
                className="px-2.5 py-1 bg-gray-800 hover:bg-gray-700 text-xs text-blue-400 rounded border border-gray-700 transition-colors disabled:opacity-50"
              >
                {testingNetwork ? 'Pinging...' : 'Test Mirror'}
              </button>
            </div>

            {networkStatus && (
              <div
                className={`p-2 rounded text-xs flex items-center justify-between ${
                  networkStatus.reachable
                    ? 'bg-green-950/40 border border-green-800/60 text-green-300'
                    : 'bg-red-950/40 border border-red-800/60 text-red-300'
                }`}
              >
                <div className="flex items-center space-x-1.5">
                  {networkStatus.reachable ? <CheckCircle2 size={13} /> : <AlertCircle size={13} />}
                  <span>{networkStatus.reachable ? 'Reachable' : 'Unreachable'}</span>
                </div>
                <span className="font-mono text-[11px]">{networkStatus.latency_ms} ms</span>
              </div>
            )}
          </div>
        </div>

        <div className="pt-4 border-t border-gray-700 flex justify-between items-center">
          <button
            onClick={() => clearCache()}
            className="flex items-center space-x-2 text-xs text-red-400 hover:text-red-300 py-1 px-2 rounded hover:bg-red-500/10 transition-colors"
          >
            <Trash2 size={14} />
            <span>Purge Cache</span>
          </button>

          <button
            onClick={handleExport}
            className="flex items-center space-x-2 text-xs text-gray-300 hover:text-white py-1 px-2 rounded hover:bg-gray-700 transition-colors"
          >
            <Download size={14} />
            <span>Export Manifest</span>
          </button>
        </div>

        {exportedJson && (
          <div className="mt-2">
            <p className="text-xs text-gray-400 mb-1">Configuration JSON:</p>
            <textarea
              readOnly
              value={exportedJson}
              className="w-full h-24 p-2 text-xs bg-gray-950 font-mono text-green-400 rounded border border-gray-700 resize-none"
            />
          </div>
        )}

        {/* Import Manifest Section */}
        <div className="space-y-2 pt-2 border-t border-gray-700">
          <p className="text-xs font-medium text-gray-300">Import Runtime Manifest JSON:</p>
          <textarea
            value={importJson}
            onChange={(e) => setImportJson(e.target.value)}
            placeholder="Paste exported DevIgnite manifest JSON here..."
            className="w-full h-16 p-2 text-xs bg-gray-950 font-mono text-gray-200 rounded border border-gray-700 resize-none focus:outline-none focus:border-blue-500"
          />
          <div className="flex items-center justify-between">
            {importSuccess && (
              <span className="text-[11px] text-green-400">{importSuccess}</span>
            )}
            <button
              onClick={handleImport}
              disabled={importing || !importJson.trim()}
              className="ml-auto px-3 py-1 bg-gray-800 hover:bg-gray-700 text-xs font-medium text-white rounded border border-gray-700 transition-colors disabled:opacity-50"
            >
              {importing ? 'Importing...' : 'Import Runtimes'}
            </button>
          </div>
        </div>

        {/* .tool-versions Compatibility Section */}
        <div className="space-y-2 pt-2 border-t border-gray-700">
          <p className="text-xs font-medium text-gray-300">Convert asdf .tool-versions to .devigniterc.json:</p>
          <textarea
            value={toolVersionsText}
            onChange={(e) => setToolVersionsText(e.target.value)}
            placeholder={"nodejs 20.11.0\npython 3.12.1"}
            className="w-full h-14 p-2 text-xs bg-gray-950 font-mono text-gray-200 rounded border border-gray-700 resize-none focus:outline-none focus:border-blue-500"
          />
          <div className="flex items-center justify-between">
            {toolVersionsMsg && (
              <span className="text-[11px] text-blue-300">{toolVersionsMsg}</span>
            )}
            <button
              onClick={handleImportToolVersions}
              disabled={!toolVersionsText.trim()}
              className="ml-auto px-3 py-1 bg-gray-800 hover:bg-gray-700 text-xs font-medium text-white rounded border border-gray-700 transition-colors disabled:opacity-50"
            >
              Convert .tool-versions
            </button>
          </div>
        </div>

        <div className="flex justify-end space-x-3 pt-4 border-t border-gray-700">
          <button
            onClick={onClose}
            className="px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 rounded-lg transition-colors"
          >
            Cancel
          </button>
          <button
            onClick={handleSave}
            disabled={isSaving}
            className="flex items-center space-x-2 px-4 py-2 text-sm font-medium text-white bg-blue-600 hover:bg-blue-500 rounded-lg transition-colors disabled:opacity-50"
          >
            <Save size={16} />
            <span>{isSaving ? 'Saving...' : 'Save Settings'}</span>
          </button>
        </div>
      </div>
    </Modal>
  );
};

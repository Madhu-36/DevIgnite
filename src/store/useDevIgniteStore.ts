import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import {
  DiagnosticReport,
  Runtime,
  RuntimeIntegrityResult,
  RuntimePin,
  RuntimeVersionProbe,
  SavedSnapshotSummary,
  SystemInfo,
} from '../types';

export type { Runtime, DiagnosticReport };

interface DevIgniteState {
  runtimes: Runtime[];
  pinnedVersions: RuntimePin[];
  snapshots: SavedSnapshotSummary[];
  diagnostics: DiagnosticReport | null;
  systemInfo: SystemInfo | null;
  isLoading: boolean;
  errorMessage: string | null;
  theme: 'dark' | 'light';
  toggleTheme: () => void;
  loadThemePreference: () => Promise<void>;
  fetchSystemInfo: () => Promise<void>;
  setErrorMessage: (msg: string | null) => void;
  fetchRuntimes: () => Promise<void>;
  fetchPinnedVersions: () => Promise<void>;
  fetchSnapshots: () => Promise<void>;
  installRuntime: (name: string, version: string) => Promise<void>;
  switchVersion: (name: string, version: string) => Promise<void>;
  uninstallRuntime: (name: string, version: string) => Promise<void>;
  pinRuntime: (name: string, version: string) => Promise<void>;
  unpinRuntime: (name: string) => Promise<void>;
  verifyRuntimeIntegrity: (name: string, version: string) => Promise<RuntimeIntegrityResult>;
  probeVersion: (name: string, version?: string | null) => Promise<RuntimeVersionProbe>;
  runDiagnostics: () => Promise<void>;
  clearCache: () => Promise<void>;
}

export const useDevIgniteStore = create<DevIgniteState>((set, get) => ({
  runtimes: [],
  pinnedVersions: [],
  snapshots: [],
  diagnostics: null,
  systemInfo: null,
  isLoading: false,
  errorMessage: null,
  theme: 'dark',

  toggleTheme: () => {
    const next = get().theme === 'dark' ? 'light' : 'dark';
    set({ theme: next });
    invoke('set_system_config', { key: 'theme', value: next }).catch(() => {});
  },

  loadThemePreference: async () => {
    try {
      const saved = await invoke<string>('get_system_config', { key: 'theme' });
      if (saved === 'light' || saved === 'dark') {
        set({ theme: saved });
      }
    } catch {
      // keep default dark theme outside Tauri runtime
    }
  },

  fetchSystemInfo: async () => {
    try {
      const systemInfo = await invoke<SystemInfo>('get_system_info');
      set({ systemInfo });
    } catch {
      // ignore outside Tauri runtime
    }
  },

  setErrorMessage: (msg) => set({ errorMessage: msg }),

  fetchRuntimes: async () => {
    set({ isLoading: true, errorMessage: null });
    try {
      const runtimes: Runtime[] = await invoke('get_installed_runtimes');
      set({ runtimes });
    } catch (error) {
      console.error('Failed to fetch runtimes', error);
      set({ errorMessage: String(error) });
    } finally {
      set({ isLoading: false });
    }
  },

  fetchPinnedVersions: async () => {
    try {
      const pinnedVersions: RuntimePin[] = await invoke('get_pinned_versions');
      set({ pinnedVersions });
    } catch (error) {
      console.error('Failed to fetch pinned versions', error);
    }
  },

  fetchSnapshots: async () => {
    try {
      const snapshots = await invoke<SavedSnapshotSummary[]>('list_workspace_snapshots_cmd');
      set({ snapshots });
    } catch (error) {
      console.error('Failed to fetch workspace snapshots', error);
    }
  },

  installRuntime: async (name, version) => {
    set({ isLoading: true, errorMessage: null });
    try {
      await invoke('install_runtime', { name, version });
      await get().fetchRuntimes();
    } catch (error) {
      console.error('Failed to install runtime', error);
      set({ errorMessage: String(error) });
      throw error;
    } finally {
      set({ isLoading: false });
    }
  },

  switchVersion: async (name, version) => {
    set({ isLoading: true, errorMessage: null });
    try {
      await invoke('switch_version', { name, version });
      await get().fetchRuntimes();
    } catch (error) {
      console.error('Failed to switch version', error);
      set({ errorMessage: String(error) });
      throw error;
    } finally {
      set({ isLoading: false });
    }
  },

  uninstallRuntime: async (name, version) => {
    set({ isLoading: true, errorMessage: null });
    try {
      await invoke('uninstall_runtime', { name, version });
      await get().fetchRuntimes();
    } catch (error) {
      console.error('Failed to uninstall runtime', error);
      set({ errorMessage: String(error) });
    } finally {
      set({ isLoading: false });
    }
  },

  pinRuntime: async (name, version) => {
    set({ errorMessage: null });
    try {
      await invoke('pin_runtime_version', { name, version });
      await get().fetchPinnedVersions();
    } catch (error) {
      console.error('Failed to pin runtime', error);
      set({ errorMessage: String(error) });
    }
  },

  unpinRuntime: async (name) => {
    set({ errorMessage: null });
    try {
      await invoke('unpin_runtime_version', { name });
      await get().fetchPinnedVersions();
    } catch (error) {
      console.error('Failed to unpin runtime', error);
      set({ errorMessage: String(error) });
    }
  },

  verifyRuntimeIntegrity: async (name, version) => {
    try {
      return await invoke<RuntimeIntegrityResult>('verify_runtime_integrity', { name, version });
    } catch (error) {
      set({ errorMessage: String(error) });
      throw error;
    }
  },

  probeVersion: async (name, version = null) => {
    try {
      return await invoke<RuntimeVersionProbe>('probe_runtime_version', {
        name,
        version,
      });
    } catch (error) {
      set({ errorMessage: String(error) });
      throw error;
    }
  },

  runDiagnostics: async () => {
    set({ isLoading: true, errorMessage: null });
    try {
      const diagnostics: DiagnosticReport = await invoke('run_diagnostics_cmd');
      set({ diagnostics });
    } catch (error) {
      console.error('Failed to run diagnostics', error);
      set({ errorMessage: String(error) });
    } finally {
      set({ isLoading: false });
    }
  },

  clearCache: async () => {
    set({ isLoading: true, errorMessage: null });
    try {
      await invoke('clear_cache');
    } catch (error) {
      console.error('Failed to clear cache', error);
      set({ errorMessage: String(error) });
    } finally {
      set({ isLoading: false });
    }
  },
}));

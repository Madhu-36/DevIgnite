import { useEffect } from 'react';

interface ShortcutOptions {
  onRefresh?: () => void;
  onOpenSettings?: () => void;
  onTriggerDoctor?: () => void;
  onShowHelp?: () => void;
}

export const useKeyboardShortcuts = ({
  onRefresh,
  onOpenSettings,
  onTriggerDoctor,
  onShowHelp,
}: ShortcutOptions) => {
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const isEditingText =
        target?.tagName === 'INPUT' || target?.tagName === 'TEXTAREA' || target?.isContentEditable;

      // Ctrl+Shift+R or Ctrl+R (without default browser reload if wanted, or F5)
      if ((event.ctrlKey || event.metaKey) && event.key === 'r') {
        if (onRefresh) {
          event.preventDefault();
          onRefresh();
        }
      }

      // Ctrl+, opens settings
      if ((event.ctrlKey || event.metaKey) && event.key === ',') {
        if (onOpenSettings) {
          event.preventDefault();
          onOpenSettings();
        }
      }

      // Ctrl+Shift+D triggers Doctor
      if ((event.ctrlKey || event.metaKey) && event.shiftKey && event.key === 'D') {
        if (onTriggerDoctor) {
          event.preventDefault();
          onTriggerDoctor();
        }
      }

      // ? opens keyboard shortcuts and CLI reference
      if (!isEditingText && event.key === '?') {
        if (onShowHelp) {
          event.preventDefault();
          onShowHelp();
        }
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [onRefresh, onOpenSettings, onTriggerDoctor, onShowHelp]);
};

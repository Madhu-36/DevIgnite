import { Component, ErrorInfo, ReactNode } from 'react';
import { AlertTriangle, RotateCcw } from 'lucide-react';

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  error: Error | null;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = {
    error: null,
  };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('DevIgnite UI crashed:', error, info.componentStack);
  }

  private handleReset = (): void => {
    this.setState({ error: null });
  };

  private handleReload = (): void => {
    window.location.reload();
  };

  render(): ReactNode {
    if (!this.state.error) {
      return this.props.children;
    }

    return (
      <div className="min-h-screen bg-gray-950 text-gray-100 flex items-center justify-center p-6 font-sans">
        <div className="max-w-lg w-full bg-gray-900 border border-red-800/60 rounded-2xl p-6 shadow-2xl space-y-4">
          <div className="flex items-center space-x-3 text-red-400">
            <AlertTriangle className="w-6 h-6 shrink-0" />
            <h1 className="text-lg font-semibold text-white">Unexpected UI Error</h1>
          </div>
          <p className="text-xs text-gray-400 leading-relaxed">
            DevIgnite encountered a rendering failure. Your installed runtimes and SQLite configuration
            remain untouched.
          </p>
          <pre className="bg-gray-950 border border-gray-800 rounded-lg p-3 text-xs text-red-300 overflow-x-auto font-mono">
            {this.state.error.message}
          </pre>
          <div className="flex items-center justify-end space-x-2 pt-2">
            <button
              onClick={this.handleReset}
              className="px-3 py-2 text-xs font-medium text-gray-300 hover:text-white bg-gray-800 hover:bg-gray-700 border border-gray-700 rounded-lg transition-colors"
            >
              Try Recovering
            </button>
            <button
              onClick={this.handleReload}
              className="flex items-center space-x-1.5 px-3 py-2 text-xs font-medium text-white bg-blue-600 hover:bg-blue-500 rounded-lg transition-colors"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              <span>Reload App</span>
            </button>
          </div>
        </div>
      </div>
    );
  }
}

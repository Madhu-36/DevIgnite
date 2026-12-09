import React from 'react';
import { Search, Filter, ArrowUpDown } from 'lucide-react';

export type RuntimeSortField = 'tool' | 'version' | 'active';

interface SearchBarProps {
  searchQuery: string;
  onSearchChange: (query: string) => void;
  selectedTool: string;
  onToolSelect: (tool: string) => void;
  sortBy?: RuntimeSortField;
  onSortChange?: (sort: RuntimeSortField) => void;
}

const TOOLS = ['all', 'node', 'python', 'go', 'rust'];

export const SearchBar: React.FC<SearchBarProps> = ({
  searchQuery,
  onSearchChange,
  selectedTool,
  onToolSelect,
  sortBy = 'tool',
  onSortChange,
}) => {
  return (
    <div className="flex flex-col sm:flex-row gap-3 items-center justify-between">
      <div className="flex items-center gap-2 w-full sm:w-auto flex-1">
        <div className="relative w-full sm:w-56">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" size={16} />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Search runtimes..."
            className="w-full bg-gray-800 border border-gray-700 text-white text-xs rounded-lg pl-9 pr-3 py-2 focus:outline-none focus:border-blue-500 transition-colors"
          />
        </div>

        {onSortChange && (
          <label className="flex items-center space-x-1.5 bg-gray-800 border border-gray-700 rounded-lg px-2.5 py-1.5 text-xs text-gray-300 shrink-0">
            <ArrowUpDown size={13} className="text-gray-400" />
            <select
              aria-label="Sort runtimes by"
              value={sortBy}
              onChange={(e) => onSortChange(e.target.value as RuntimeSortField)}
              className="bg-transparent text-xs text-gray-200 focus:outline-none cursor-pointer"
            >
              <option value="tool" className="bg-gray-900">
                Tool
              </option>
              <option value="active" className="bg-gray-900">
                Active first
              </option>
              <option value="version" className="bg-gray-900">
                Version
              </option>
            </select>
          </label>
        )}
      </div>

      <div className="flex items-center space-x-1 bg-gray-800 p-1 rounded-lg border border-gray-700 w-full sm:w-auto overflow-x-auto">
        <Filter size={14} className="text-gray-400 ml-2 mr-1 hidden sm:block shrink-0" />
        {TOOLS.map((tool) => (
          <button
            key={tool}
            onClick={() => onToolSelect(tool)}
            className={`px-3 py-1 text-xs rounded-md capitalize transition-all font-medium ${
              selectedTool === tool
                ? 'bg-blue-600 text-white shadow-sm'
                : 'text-gray-400 hover:text-white hover:bg-gray-700/50'
            }`}
          >
            {tool}
          </button>
        ))}
      </div>
    </div>
  );
};

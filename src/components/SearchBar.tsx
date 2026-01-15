import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface SearchResult {
    text: string;
    score: number;
}

export default function SearchBar() {
    const [query, setQuery] = useState('');
    const [results, setResults] = useState<SearchResult[]>([]);
    const [isOpen, setIsOpen] = useState(false);

    useEffect(() => {
        const handleKeyDown = (e: KeyboardEvent) => {
            if (e.metaKey && e.key === 'k') {
                e.preventDefault();
                setIsOpen(prev => !prev);
            }
        };
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, []);

    const handleSearch = async (e: React.FormEvent) => {
        e.preventDefault();
        try {
            console.log("Searching for:", query);
            const res = await invoke<SearchResult[]>('search', { query });
            console.log("Results:", res);
            setResults(res);
        } catch (error) {
            console.error("Search failed:", error);
        }
    };

    if (!isOpen) return null;

    return (
        <div className="fixed inset-0 bg-black/50 z-50 flex items-start justify-center pt-[10vh]">
            <div className="bg-[#1e1e1e] w-[600px] rounded-xl shadow-2xl border border-[#333] overflow-hidden">
                <form onSubmit={handleSearch} className="p-4 border-b border-[#333]">
                    <div className="flex items-center gap-2">
                        <span className="text-gray-400">🔍</span>
                        <input 
                            autoFocus
                            className="bg-transparent w-full text-white outline-none text-lg"
                            placeholder="Ask Cognit..."
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                        />
                        <button type="submit" className="text-xs bg-blue-600 text-white px-2 py-1 rounded">
                            Enter
                        </button>
                    </div>
                </form>
                
                <div className="max-h-[60vh] overflow-y-auto">
                    {results.length === 0 && query && (
                         <div className="p-4 text-center text-gray-500 text-sm">No results found</div>
                    )}
                    {results.map((res, i) => (
                        <div key={i} className="p-4 border-b border-[#333] hover:bg-[#252525] cursor-pointer">
                            <p className="text-gray-200 text-sm line-clamp-3">{res.text}</p>
                            <span className="text-xs text-blue-400 mt-1 block">Score: {res.score.toFixed(3)}</span>
                        </div>
                    ))}
                </div>
            </div>
            
            {/* Click outside to close */}
            <div className="absolute inset-0 -z-10" onClick={() => setIsOpen(false)} />
        </div>
    );
}

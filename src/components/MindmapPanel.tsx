import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface SearchResult {
    text: string;
    score: number;
}

interface MindmapNode {
    id: string;
    label: string;
    x: number;
    y: number;
    children: MindmapNode[];
}

interface MindmapPanelProps {
    isOpen: boolean;
    onClose: () => void;
}

export default function MindmapPanel({ isOpen, onClose }: MindmapPanelProps) {
    const [query, setQuery] = useState('');
    const [nodes, setNodes] = useState<MindmapNode[]>([]);
    const [isLoading, setIsLoading] = useState(false);

    const generateMindmap = async () => {
        if (!query.trim()) return;
        
        setIsLoading(true);
        try {
            // Get related documents
            const results = await invoke<SearchResult[]>('search', { query });
            
            // Create mindmap structure
            const centerX = 400;
            const centerY = 300;
            const radius = 200;
            
            const mindmapNodes: MindmapNode[] = results.map((result, i) => {
                const angle = (2 * Math.PI * i) / results.length;
                return {
                    id: `node-${i}`,
                    label: result.text.substring(0, 50) + '...',
                    x: centerX + radius * Math.cos(angle),
                    y: centerY + radius * Math.sin(angle),
                    children: []
                };
            });
            
            setNodes(mindmapNodes);
        } catch (error) {
            console.error('Mindmap generation failed:', error);
        } finally {
            setIsLoading(false);
        }
    };

    if (!isOpen) return null;

    return (
        <div className="fixed inset-0 bg-black/80 flex items-center justify-center z-50">
            <div className="bg-[#12121a] rounded-xl w-[900px] h-[600px] border border-[#333] shadow-2xl flex flex-col overflow-hidden">
                {/* Header */}
                <div className="flex items-center justify-between p-4 border-b border-[#333]">
                    <h2 className="text-white font-semibold text-lg">🧠 Mindmap View</h2>
                    <button onClick={onClose} className="text-gray-400 hover:text-white text-xl">✕</button>
                </div>

                {/* Search */}
                <div className="p-4 border-b border-[#333] flex gap-2">
                    <input
                        type="text"
                        value={query}
                        onChange={(e) => setQuery(e.target.value)}
                        placeholder="Enter a topic to visualize..."
                        className="flex-1 bg-[#1a1a24] text-white px-4 py-2 rounded-lg border border-[#444] outline-none focus:border-blue-500"
                    />
                    <button 
                        onClick={generateMindmap}
                        disabled={isLoading}
                        className="px-6 py-2 bg-gradient-to-r from-blue-500 to-purple-500 text-white rounded-lg hover:opacity-90 disabled:opacity-50"
                    >
                        {isLoading ? 'Generating...' : 'Generate'}
                    </button>
                </div>

                {/* Canvas */}
                <div className="flex-1 relative bg-[#0a0a0f]">
                    {nodes.length === 0 ? (
                        <div className="absolute inset-0 flex items-center justify-center text-gray-500">
                            Enter a topic and click Generate to create a mindmap
                        </div>
                    ) : (
                        <svg className="w-full h-full">
                            {/* Central node */}
                            <circle cx="400" cy="300" r="60" fill="url(#gradient)" />
                            <text x="400" y="305" textAnchor="middle" fill="white" fontSize="14" fontWeight="bold">
                                {query}
                            </text>
                            
                            {/* Lines */}
                            {nodes.map((node) => (
                                <line
                                    key={`line-${node.id}`}
                                    x1="400"
                                    y1="300"
                                    x2={node.x}
                                    y2={node.y}
                                    stroke="#3b82f6"
                                    strokeWidth="2"
                                    opacity="0.5"
                                />
                            ))}
                            
                            {/* Child nodes */}
                            {nodes.map((node) => (
                                <g key={node.id}>
                                    <circle cx={node.x} cy={node.y} r="40" fill="#1a1a2e" stroke="#3b82f6" strokeWidth="1" />
                                    <foreignObject x={node.x - 35} y={node.y - 15} width="70" height="30">
                                        <div className="text-white text-[8px] text-center leading-tight overflow-hidden">
                                            {node.label}
                                        </div>
                                    </foreignObject>
                                </g>
                            ))}
                            
                            {/* Gradient definition */}
                            <defs>
                                <radialGradient id="gradient" cx="50%" cy="50%" r="50%">
                                    <stop offset="0%" stopColor="#3b82f6" />
                                    <stop offset="100%" stopColor="#8b5cf6" />
                                </radialGradient>
                            </defs>
                        </svg>
                    )}
                </div>
            </div>
        </div>
    );
}

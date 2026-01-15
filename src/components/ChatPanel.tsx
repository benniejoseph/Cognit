import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface Message {
    role: 'user' | 'assistant';
    content: string;
    sources?: string[];
}

interface ChatResponse {
    answer: string;
    sources: string[];
}

type LLMProvider = 'gemini' | 'openai' | 'claude';

const PROVIDERS: { id: LLMProvider; name: string; icon: string }[] = [
    { id: 'gemini', name: 'Gemini', icon: '✨' },
    { id: 'openai', name: 'OpenAI', icon: '🤖' },
    { id: 'claude', name: 'Claude', icon: '🎭' },
];

export default function ChatPanel() {
    const [isOpen, setIsOpen] = useState(false);
    const [messages, setMessages] = useState<Message[]>([]);
    const [input, setInput] = useState('');
    const [isLoading, setIsLoading] = useState(false);
    const [apiKey, setApiKey] = useState('');
    const [provider, setProvider] = useState<LLMProvider>('gemini');
    const [showSettings, setShowSettings] = useState(false);
    const messagesEndRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        // Load saved settings
        const savedKey = localStorage.getItem(`${provider}_api_key`) || '';
        const savedProvider = localStorage.getItem('llm_provider') as LLMProvider || 'gemini';
        setApiKey(savedKey);
        setProvider(savedProvider);
        
        const handleKeyDown = (e: KeyboardEvent) => {
            if (e.metaKey && e.shiftKey && e.key === 'k') {
                e.preventDefault();
                setIsOpen(prev => !prev);
            }
        };
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, []);

    useEffect(() => {
        // Load API key when provider changes
        const savedKey = localStorage.getItem(`${provider}_api_key`) || '';
        setApiKey(savedKey);
    }, [provider]);

    useEffect(() => {
        messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
    }, [messages]);

    const saveSettings = () => {
        localStorage.setItem(`${provider}_api_key`, apiKey);
        localStorage.setItem('llm_provider', provider);
        setShowSettings(false);
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!input.trim() || !apiKey) {
            if (!apiKey) setShowSettings(true);
            return;
        }

        const userMessage: Message = { role: 'user', content: input };
        setMessages(prev => [...prev, userMessage]);
        const currentInput = input;
        setInput('');
        setIsLoading(true);

        try {
            const response = await invoke<ChatResponse>('chat', { 
                query: currentInput, 
                apiKey,
                provider
            });
            
            const assistantMessage: Message = { 
                role: 'assistant', 
                content: response.answer,
                sources: response.sources
            };
            setMessages(prev => [...prev, assistantMessage]);
        } catch (error) {
            const errorMessage: Message = { 
                role: 'assistant', 
                content: `Error: ${error}` 
            };
            setMessages(prev => [...prev, errorMessage]);
        } finally {
            setIsLoading(false);
        }
    };

    if (!isOpen) return null;

    return (
        <div className="fixed right-0 top-0 h-full w-[420px] bg-[#12121a] border-l border-[#2a2a3a] flex flex-col z-50 shadow-2xl animate-slide-right">
            {/* Header */}
            <div className="flex items-center justify-between p-4 border-b border-[#2a2a3a]">
                <div className="flex items-center gap-2">
                    <span className="text-xl">💬</span>
                    <h2 className="text-white font-semibold">Cognit Chat</h2>
                </div>
                <div className="flex gap-2">
                    <button 
                        onClick={() => setShowSettings(!showSettings)}
                        className="text-gray-400 hover:text-white text-sm px-2 py-1 rounded hover:bg-[#252530]"
                    >
                        ⚙️
                    </button>
                    <button 
                        onClick={() => setIsOpen(false)}
                        className="text-gray-400 hover:text-white px-2 py-1 rounded hover:bg-[#252530]"
                    >
                        ✕
                    </button>
                </div>
            </div>

            {/* Settings Panel */}
            {showSettings && (
                <div className="p-4 bg-[#1a1a24] border-b border-[#2a2a3a] space-y-4">
                    {/* Provider Selector */}
                    <div>
                        <label className="text-xs text-gray-400 block mb-2">LLM Provider</label>
                        <div className="flex gap-2">
                            {PROVIDERS.map(p => (
                                <button
                                    key={p.id}
                                    onClick={() => setProvider(p.id)}
                                    className={`flex-1 px-3 py-2 rounded-lg text-sm flex items-center justify-center gap-1 transition ${
                                        provider === p.id 
                                            ? 'bg-gradient-to-r from-blue-500 to-purple-500 text-white' 
                                            : 'bg-[#252530] text-gray-400 hover:text-white'
                                    }`}
                                >
                                    <span>{p.icon}</span>
                                    <span>{p.name}</span>
                                </button>
                            ))}
                        </div>
                    </div>
                    
                    {/* API Key */}
                    <div>
                        <label className="text-xs text-gray-400 block mb-2">
                            {provider.charAt(0).toUpperCase() + provider.slice(1)} API Key
                        </label>
                        <div className="flex gap-2">
                            <input
                                type="password"
                                value={apiKey}
                                onChange={(e) => setApiKey(e.target.value)}
                                className="flex-1 bg-[#0a0a0f] text-white text-sm px-3 py-2 rounded-lg border border-[#2a2a3a] outline-none focus:border-blue-500"
                                placeholder="Enter API key..."
                            />
                            <button 
                                onClick={saveSettings}
                                className="px-4 py-2 bg-green-600 text-white text-sm rounded-lg hover:bg-green-700"
                            >
                                Save
                            </button>
                        </div>
                    </div>
                </div>
            )}

            {/* Provider Badge */}
            <div className="px-4 py-2 flex items-center gap-2 text-xs text-gray-500">
                <span>Using:</span>
                <span className="px-2 py-0.5 bg-[#252530] rounded text-gray-400">
                    {PROVIDERS.find(p => p.id === provider)?.icon} {provider}
                </span>
            </div>

            {/* Messages */}
            <div className="flex-1 overflow-y-auto p-4 space-y-4">
                {messages.length === 0 && (
                    <div className="text-center text-gray-500 mt-10">
                        <p className="text-lg mb-2">Ask Cognit anything</p>
                        <p className="text-sm">Your documents will be used as context</p>
                    </div>
                )}
                {messages.map((msg, i) => (
                    <div key={i} className={`${msg.role === 'user' ? 'ml-8' : 'mr-8'}`}>
                        <div className={`p-3 rounded-xl ${
                            msg.role === 'user' 
                                ? 'bg-gradient-to-r from-blue-600 to-blue-500 text-white' 
                                : 'bg-[#1a1a24] text-gray-200 border border-[#2a2a3a]'
                        }`}>
                            <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
                        </div>
                        {msg.sources && msg.sources.length > 0 && (
                            <div className="mt-2 text-xs text-gray-500">
                                <p className="font-medium mb-1">Sources:</p>
                                {msg.sources.map((s, j) => (
                                    <p key={j} className="text-gray-600 truncate">• {s}</p>
                                ))}
                            </div>
                        )}
                    </div>
                ))}
                {isLoading && (
                    <div className="mr-8">
                        <div className="p-3 rounded-xl bg-[#1a1a24] text-gray-400 border border-[#2a2a3a]">
                            <p className="text-sm animate-pulse">Thinking...</p>
                        </div>
                    </div>
                )}
                <div ref={messagesEndRef} />
            </div>

            {/* Input */}
            <form onSubmit={handleSubmit} className="p-4 border-t border-[#2a2a3a]">
                <div className="flex gap-2">
                    <input
                        type="text"
                        value={input}
                        onChange={(e) => setInput(e.target.value)}
                        placeholder="Ask about your documents..."
                        className="flex-1 bg-[#1a1a24] text-white px-4 py-3 rounded-xl outline-none border border-[#2a2a3a] focus:border-blue-500"
                        disabled={isLoading}
                    />
                    <button 
                        type="submit"
                        disabled={isLoading}
                        className="px-5 py-3 bg-gradient-to-r from-blue-500 to-purple-500 text-white rounded-xl hover:opacity-90 disabled:opacity-50"
                    >
                        Send
                    </button>
                </div>
            </form>
        </div>
    );
}

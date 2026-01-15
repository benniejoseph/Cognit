import { useState, useEffect } from 'react';
import { open, save } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';

interface SettingsPanelProps {
    isOpen: boolean;
    onClose: () => void;
}

export default function SettingsPanel({ isOpen, onClose }: SettingsPanelProps) {
    const [watchFolder, setWatchFolder] = useState<string>('');
    const [geminiKey, setGeminiKey] = useState<string>('');
    const [status, setStatus] = useState<string>('');

    useEffect(() => {
        const savedFolder = localStorage.getItem('watch_folder');
        const savedKey = localStorage.getItem('gemini_api_key');
        if (savedFolder) setWatchFolder(savedFolder);
        if (savedKey) setGeminiKey(savedKey);
    }, [isOpen]);

    const handleSelectFolder = async () => {
        const selected = await open({ directory: true, multiple: false, title: 'Select Watch Folder' });
        if (selected && typeof selected === 'string') {
            setWatchFolder(selected);
            localStorage.setItem('watch_folder', selected);
        }
    };

    const handleSaveKey = () => {
        localStorage.setItem('gemini_api_key', geminiKey);
        setStatus('API key saved!');
        setTimeout(() => setStatus(''), 2000);
    };

    const handleExport = async () => {
        const path = await save({ 
            defaultPath: 'cognit-backup.zip',
            filters: [{ name: 'Zip', extensions: ['zip'] }]
        });
        if (path) {
            setStatus('Exporting...');
            try {
                const result = await invoke<string>('export_kb', { exportPath: path });
                setStatus(result);
            } catch (e) {
                setStatus(`Error: ${e}`);
            }
        }
    };

    const handleImport = async () => {
        const path = await open({ 
            filters: [{ name: 'Zip', extensions: ['zip'] }],
            multiple: false
        });
        if (path && typeof path === 'string') {
            setStatus('Importing...');
            try {
                const result = await invoke<string>('import_kb', { importPath: path });
                setStatus(result);
            } catch (e) {
                setStatus(`Error: ${e}`);
            }
        }
    };

    if (!isOpen) return null;

    return (
        <div className="fixed inset-0 bg-black/60 flex items-center justify-center z-50 animate-fade-in">
            <div className="bg-[#12121a] rounded-xl w-[520px] border border-[#2a2a3a] shadow-2xl">
                {/* Header */}
                <div className="flex items-center justify-between p-4 border-b border-[#2a2a3a]">
                    <h2 className="text-white font-semibold text-lg">⚙️ Settings</h2>
                    <button onClick={onClose} className="text-gray-400 hover:text-white text-xl">✕</button>
                </div>

                {/* Content */}
                <div className="p-6 space-y-6">
                    {/* Watch Folder */}
                    <div>
                        <label className="text-sm text-gray-400 block mb-2">Watch Folder</label>
                        <div className="flex gap-2">
                            <input
                                type="text"
                                value={watchFolder}
                                readOnly
                                placeholder="Default: App Data Directory"
                                className="flex-1 bg-[#0a0a0f] text-white text-sm px-3 py-2 rounded-lg border border-[#2a2a3a] outline-none"
                            />
                            <button onClick={handleSelectFolder} className="px-4 py-2 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
                                Browse
                            </button>
                        </div>
                    </div>

                    {/* API Key */}
                    <div>
                        <label className="text-sm text-gray-400 block mb-2">Gemini API Key</label>
                        <div className="flex gap-2">
                            <input
                                type="password"
                                value={geminiKey}
                                onChange={(e) => setGeminiKey(e.target.value)}
                                placeholder="AIza..."
                                className="flex-1 bg-[#0a0a0f] text-white text-sm px-3 py-2 rounded-lg border border-[#2a2a3a] outline-none"
                            />
                            <button onClick={handleSaveKey} className="px-4 py-2 bg-green-600 text-white text-sm rounded-lg hover:bg-green-700">
                                Save
                            </button>
                        </div>
                    </div>

                    {/* Export/Import */}
                    <div>
                        <label className="text-sm text-gray-400 block mb-2">Knowledge Base</label>
                        <div className="flex gap-2">
                            <button 
                                onClick={handleExport}
                                className="flex-1 px-4 py-2 bg-[#1a1a24] text-white text-sm rounded-lg border border-[#2a2a3a] hover:bg-[#252530]"
                            >
                                📤 Export Backup
                            </button>
                            <button 
                                onClick={handleImport}
                                className="flex-1 px-4 py-2 bg-[#1a1a24] text-white text-sm rounded-lg border border-[#2a2a3a] hover:bg-[#252530]"
                            >
                                📥 Import Backup
                            </button>
                        </div>
                    </div>

                    {/* Status Message */}
                    {status && (
                        <div className="text-sm text-center text-blue-400 bg-blue-500/10 py-2 px-4 rounded-lg">
                            {status}
                        </div>
                    )}
                </div>

                {/* Footer */}
                <div className="p-4 border-t border-[#2a2a3a] flex justify-end">
                    <button onClick={onClose} className="px-6 py-2 bg-[#252530] text-white rounded-lg hover:bg-[#2a2a3a]">
                        Done
                    </button>
                </div>
            </div>
        </div>
    );
}

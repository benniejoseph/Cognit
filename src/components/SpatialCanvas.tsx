import { Tldraw, Editor, createShapeId } from 'tldraw'
import 'tldraw/tldraw.css'
import { DocumentShapeUtil } from '../shapes/DocumentShape'
import { useCallback, useState, useEffect } from 'react';
import SearchBar from './SearchBar';
import ChatPanel from './ChatPanel';
import SettingsPanel from './SettingsPanel';
import MindmapPanel from './MindmapPanel';

const customShapeUtils = [DocumentShapeUtil]

export default function SpatialCanvas() {
    const [editor, setEditor] = useState<Editor | null>(null);
    const [settingsOpen, setSettingsOpen] = useState(false);
    const [mindmapOpen, setMindmapOpen] = useState(false);

    useEffect(() => {
        const handleKeyDown = (e: KeyboardEvent) => {
            if (e.metaKey && e.key === ',') {
                e.preventDefault();
                setSettingsOpen(prev => !prev);
            }
        };
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, []);

    const onDrop = useCallback((e: React.DragEvent<HTMLDivElement>) => {
        e.preventDefault();
        const files = Array.from(e.dataTransfer.files);
        if (files.length === 0 || !editor) return;

        const { clientX, clientY } = e;
        const pagePoint = editor.screenToPage({ x: clientX, y: clientY });

        files.forEach((file, i) => {
            // @ts-ignore - Tauri provides path on File object
            const path = file.path || file.name; 
            
            editor.createShape({
                id: createShapeId(),
                type: 'document',
                x: pagePoint.x + i * 20,
                y: pagePoint.y + i * 20,
                props: {
                    filename: file.name,
                    path: path,
                    processed: true
                }
            })
        });
    }, [editor]);

	return (
		<div 
            style={{ position: 'fixed', inset: 0 }}
            onDrop={onDrop}
            onDragOver={(e) => e.preventDefault()}
        >
			<Tldraw 
                persistenceKey="cognit-canvas" 
                shapeUtils={customShapeUtils}
                onMount={setEditor}
            />
            
            {/* Top Bar */}
            <div className="fixed top-4 right-4 z-40 flex gap-2">
                <button
                    onClick={() => setMindmapOpen(true)}
                    className="bg-gradient-to-r from-blue-500 to-purple-500 text-white px-3 py-2 rounded-lg text-sm hover:opacity-90"
                >
                    🧠 Mindmap
                </button>
                <button
                    onClick={() => setSettingsOpen(true)}
                    className="bg-[#1a1a1a] text-white px-3 py-2 rounded-lg border border-[#333] hover:bg-[#252525] text-sm"
                >
                    ⚙️ Settings
                </button>
            </div>
            
            <SearchBar />
            <ChatPanel />
            <SettingsPanel isOpen={settingsOpen} onClose={() => setSettingsOpen(false)} />
            <MindmapPanel isOpen={mindmapOpen} onClose={() => setMindmapOpen(false)} />
		</div>
	)
}

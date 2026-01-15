import { BaseBoxShapeUtil, HTMLContainer, TLBaseShape, RecordProps, T } from 'tldraw'

export type DocumentShape = TLBaseShape<
    'document',
    {
        w: number
        h: number
        filename: string
        path: string
        processed: boolean
    }
>

export class DocumentShapeUtil extends BaseBoxShapeUtil<DocumentShape> {
    static override type = 'document' as const
    static override props: RecordProps<DocumentShape> = {
        w: T.number,
        h: T.number,
        filename: T.string,
        path: T.string,
        processed: T.boolean,
    }

    override getDefaultProps(): DocumentShape['props'] {
        return {
            w: 220,
            h: 140,
            filename: 'New Document',
            path: '',
            processed: false,
        }
    }

    override component(shape: DocumentShape) {
        const extension = shape.props.filename.split('.').pop()?.toLowerCase() || '';
        const iconMap: Record<string, string> = {
            pdf: '📕',
            txt: '📄',
            md: '📝',
            json: '📊',
            js: '🟨',
            ts: '🔷',
            py: '🐍',
        };
        const icon = iconMap[extension] || '📁';

        return (
            <HTMLContainer style={{ pointerEvents: 'all' }}>
                <div 
                    className="w-full h-full rounded-xl p-3 flex flex-col transition-all duration-200 hover:scale-[1.02] cursor-pointer"
                    style={{
                        background: 'linear-gradient(135deg, #1a1a2e 0%, #16162a 100%)',
                        border: '1px solid rgba(255,255,255,0.1)',
                        boxShadow: '0 4px 24px rgba(0,0,0,0.4)',
                    }}
                >
                    {/* Header */}
                    <div className="flex items-center gap-2 mb-2">
                        <span className="text-xl">{icon}</span>
                        <span className="text-white text-sm font-semibold truncate flex-1">
                            {shape.props.filename}
                        </span>
                        <div 
                            className={`w-2.5 h-2.5 rounded-full ${shape.props.processed ? 'bg-green-400' : 'bg-amber-400'}`}
                            style={{ boxShadow: shape.props.processed ? '0 0 8px #4ade80' : '0 0 8px #fbbf24' }}
                        />
                    </div>
                    
                    {/* Path */}
                    <div className="flex-1 bg-black/30 rounded-lg p-2 overflow-hidden">
                        <span className="text-gray-500 text-[10px] break-all leading-tight">
                            {shape.props.path}
                        </span>
                    </div>

                    {/* Status */}
                    <div className="mt-2 text-[10px] text-gray-400">
                        {shape.props.processed ? '✓ Indexed' : '⏳ Processing...'}
                    </div>
                </div>
            </HTMLContainer>
        )
    }

    override indicator(shape: DocumentShape) {
        return <rect width={shape.props.w} height={shape.props.h} rx={12} />
    }
}

def with_scope(ports, archive, member):
    modules=[(name,member(archive,suffix)) for name,suffix in (
        ('indexed_scope_planner','🧭️indexed-scope-planner/🦀️.rs'),
        ('compact_scope_buffer','📦️compact-scope-buffer/🦀️.rs'),
        ('compact_scope_build','🧰️compact-scope-build/🦀️.rs'),
        ('painter_prepare','🎨️painter-prepare/🦀️.rs'),
    )]
    parts=[f'mod {name} {{\n{text}\n}}' for name,text in modules]
    parts.extend((
        'pub use compact_scope_buffer::CanvasCompactScopeBuffer;',
        'pub use compact_scope_build::{CanvasCompactScopeBuild,CanvasScopeBuildStep};',
        'pub use painter_prepare::*;',
        'extern crate self as semio_ui_theme;pub mod geometry {pub use crate::Rect;}',
        '#[derive(Clone,Copy)]pub struct Viewport;',
        'pub struct CanvasRasterRequests;impl CanvasRasterRequests{fn new(_:usize,_:usize)->Self{Self}}',
    ))
    start=ports.index('pub struct CanvasMountedPainterSettings{')
    end=ports.index('#[derive(Default)]pub struct CanvasMountedHandoff;',start)
    ports=ports[:start]+ports[end:]
    ports=ports.replace('#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum CanvasMountedPainterStep{Pending,Ready,Refused}\n','')
    ports=ports.replace('pub struct CanvasSceneUpdate;', 'pub struct CanvasSceneUpdate{pub viewport:Viewport}')
    ports=ports.replace('pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>}',
                        'pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>,ops:CanvasCompactScopeBuffer}')
    ports=ports.replace('pub rasters:usize}', 'pub rasters:usize,pub held:Option<CanvasGroupPainter>}')
    ports=ports.replace('output.rasters=painter.rasters.len();', 'output.rasters=painter.rasters.len();output.held=Some(painter);')
    source=member(archive,'🔷️shape-fills-and-render/🦀️.rs')
    start=source.index('    pub fn assemble_original(')
    end=source.index('    /// 🧩 Paints',start)
    parts.append('''impl CanvasGroupPainter{
        fn new(layers:Vec<CanvasLayer>,ops:CanvasCompactScopeBuffer,rasters:Vec<(String,String)>,_:CanvasRasterRequests,
               _:Viewport,_:Rect,_:usize,_:usize,_:bool,_:bool,_:bool)->Self{Self{layers,ops,rasters}}
'''+source[start:end]+'\n}')
    return ports+'\n'+'\n'.join(parts)

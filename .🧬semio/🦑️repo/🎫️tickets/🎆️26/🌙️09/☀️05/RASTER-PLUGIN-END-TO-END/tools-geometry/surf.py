import sys,os,difflib
P='🧰️framework/🔨️modules/🗺️surface/🎨️paint'
root,out,write=sys.argv[1],sys.argv[2],sys.argv[3]=='write'
diff=[]
def edit(f,fn):
    p=f'{root}/{P}/{f}'
    old=open(p,encoding='utf-8').read(); new=fn(old)
    if new==old: return
    diff.extend(difflib.unified_diff(old.splitlines(True),new.splitlines(True),f'a/{P}/{f}',f'b/{P}/{f}'))
    if write: open(p,'w',encoding='utf-8').write(new)
def once(t,a,b):
    assert t.count(a)==1,(a,t.count(a)); return t.replace(a,b)
def add_use(after,line):
    return lambda t: once(t,after,after+line)
KEY='use semio_framework_surface_paint_compositing::layer_pixel_buffer_key;\n'
edit('✍️gesture/👣️retouch-preview/🦀️.rs',add_use('use super::super::{LayerNode,RasterHost};\n',KEY))
edit('✍️gesture/⏳️settling/🦀️.rs',add_use('use super::super::{LayerNode,RasterHost};\n',KEY))
edit('✍️gesture/🦀️.rs',lambda t: once(once(t,'use std::sync::atomic::{AtomicU64,Ordering};\n','use std::sync::atomic::{AtomicU64,Ordering};\n'+KEY),'fn inverted(matrix:Affine)->Option<Affine>{','pub(super) fn inverted(matrix:Affine)->Option<Affine>{'))
edit('⌨️keyboard/🦀️.rs',add_use('use super::{gesture, Affine, Point, PaintTarget, PixelCursor, PixelExtent, PixelKeyInput, PixelKeyOutcome, PixelKeyTool, PixelMarquee, RasterHost};\n','use semio_framework_surface_paint_stroke::{EditParams,PaintEditCommand};\n'))
def tools(t):
    t=once(t,'let to = placement.inverse() * self.pixel_tools.hover?;','let to = gesture::inverted(placement)? * self.pixel_tools.hover?;')
    t=once(t,'if let Some((placement, _)) = gesture::target(self, &self.document.layers, &gesture.command.layer_id, Affine::IDENTITY, false) {\n                    let local = placement.inverse() * end;',
      'if let Some((placement, back)) = gesture::target(self, &self.document.layers, &gesture.command.layer_id, Affine::IDENTITY, false).and_then(|(placement, _)| Some((placement, gesture::inverted(placement)?))) {\n                    let local = back * end;')
    return t
edit('🖌️pixel-tools/🦀️.rs',tools)
edit('🧭️view-aids/🦀️.rs',lambda t: t.replace('self.transform.modifiers.ctrl','self.transform.modifiers().ctrl'))
open(out,'w',encoding='utf-8').write(''.join(diff))
print(sum(l.startswith('+++') for l in diff),'files')

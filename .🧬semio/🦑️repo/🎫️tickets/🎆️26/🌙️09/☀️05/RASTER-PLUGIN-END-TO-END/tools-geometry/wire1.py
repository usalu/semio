X='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
import re
def sub(p,old,new):
    s=open(p,encoding='utf-8').read(); assert s.count(old)==1,(p,old,s.count(old)); open(p,'w',encoding='utf-8').write(s.replace(old,new))
a=X+'/🔁️action-bridge/🦀️.rs'
rows=''.join(f'        "{i}" => RasterCommand::{v}(decode(action, {h}())?),\n' for i,v,h in [("transformLayer","TransformLayer","layer"),("transformSelection","TransformSelection","layer"),("nudgeLayer","NudgeLayer","plain"),("resizeImage","ResizeImage","plain"),("changeCanvasSize","ChangeCanvasSize","plain"),("cropCanvas","CropCanvas","plain")])
s=open(a,encoding='utf-8').read()
if '"transformLayer"' not in s: sub(a,'        "transformImage" => ',rows+'        "transformImage" => ')
m=X+'/🎭️modes/✏️edit/🦀️.rs'
s=open(m,encoding='utf-8').read()
line=[l for l in s.split('\n') if l.startswith('pub const RASTER_TOOLS')][0]
if '"transformFree"' not in line:
    n=int(re.search(r'\[&str; (\d+)\]',line).group(1))
    new=line.replace(f'; {n}]',f'; {n+3}]').replace('"selectLayers", ','"selectLayers", "transformMove", "transformFree", "transformCrop", ')
    sub(m,line,new)
c=X+'/📦️packages/🦀️rust/Cargo.toml'
if 'editor-geometry-work' not in open(c,encoding='utf-8').read():
    sub(c,'semio-s-artifact-raster-raster-editor-commands = { workspace = true }\n','semio-s-artifact-raster-raster-editor-commands = { workspace = true }\nsemio-s-artifact-raster-raster-editor-geometry-work = { workspace = true }\n')

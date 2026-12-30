"""🎥️ Only the zoom fix (patch 41) on a site's shell bundle: an unplaced camera over a framed drawing is framed again: `fallback-zoom.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
for old, new in (
    ('(this.framed&&ew(this.camera,this.framed.camera)?this.framed.request:null)', '(this.framed?ew(this.camera,this.framed.camera)?this.framed.request:ew(this.camera,{x:0,y:0,zoom:1})?e??null:null:null)'),
    ('updateCamera(e){this.camera=e}', 'updateCamera(e){this.camera=e,this.framed&&ew(e,{x:0,y:0,zoom:1})&&this.syncFraming()}'),
):
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)
open(shell, "w").write(text)

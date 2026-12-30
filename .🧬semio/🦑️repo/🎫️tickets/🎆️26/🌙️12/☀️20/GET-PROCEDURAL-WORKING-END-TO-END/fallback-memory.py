"""🧠️ On top of the zoom fix: the camera a person chose for one framing of one surface and window survives the canvas remount; a new document or example brings a new framing revision and is fitted afresh: `fallback-memory.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
for old, new in (
    ('return S.current=Ie,C.current=null,Ie}', 'return Ie.semioKey=JSON.stringify([t.surfaceId,f??null]),S.current=Ie,C.current=null,Ie}'),
    ('this.onCameraChange=r,this.onPointer=s,this.lane=', 'this.onCameraChange=(c,o)=>{o==="gesture"&&this.framed&&(globalThis.__semioCameras??=new Map).set(this.semioKey+this.framed.request.revision,c),r(c,o)},this.onPointer=s,this.lane='),
    ('s=r&&qhe(r,this.logicalWidth,this.logicalHeight,this.readInsets?.());if(!r||!s)return;', 's=r&&(globalThis.__semioCameras?.get(this.semioKey+r.revision)||qhe(r,this.logicalWidth,this.logicalHeight,this.readInsets?.()));if(!r||!s)return;'),
    ('return s&&this.moveCamera(s),!!s}moveCamera(e){', 'return s&&(this.moveCamera(s),globalThis.__semioCameras?.forEach((c,k,m)=>{k.startsWith(this.semioKey)&&m.delete(k)})),!!s}moveCamera(e){'),
    ('moveCamera(e){this.camera=e,this.onCameraChange(e,"gesture")}', 'moveCamera(e){this.camera=e,this.onCameraChange(e,"gesture"),this.frame.request()}'),
):
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)
open(shell, "w").write(text)

"""🛑️ Patch 57 as a shell-bundle edit: the page never cancels an evaluation by itself, only an unusable extension is listed as failed,
and a listed failure leaves when the program starts evaluating again: `fallback-halt.py <site>`; then `fallback-rename.py <published>
<site>` and `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('f=A.useRef(!1),p=s.scene?U3e(s.scene):null;A.useEffect(()=>{u?!f.current&&p?.phase==="running"&&(f.current=!0,o({controllerId:t.controllerId,action:p.cancel,args:{surfaceId:t.surfaceId}})):f.current=!1},[u,p?.phase,p?.cancel,o,t.controllerId,t.surfaceId]);',
     'p=s.scene?U3e(s.scene):null,f=A.useRef(p?.phase);A.useEffect(()=>{if(f.current!==void 0&&f.current!=="running"&&p?.phase==="running")for(const e of eS().failures)e.kind==="extension"&&RUe("extension",e.id);f.current=p?.phase},[p?.phase]);')
swap('f.code!=="extension.request-cancelled"&&hj({kind:"extension",id:n,code:f.code}),',
     'f.code==="extension.request-cancelled"||(["extension.missing","extension.invoke-unavailable","extension.invoke-failed","extension.worker-lost","extension.request-unanswered"].includes(f.code)?hj({kind:"extension",id:n,code:f.code}):RUe("extension",n)),')
swap(',hj({kind:"extension",id:b,code:"extension.invoke-failed"}))}).finally(m)', ')}).finally(m)')
open(shell, "w").write(text)

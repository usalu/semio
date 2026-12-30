"""🪟️ Shell-bundle fix only, no worker gate: the first mounted document keeps its requester, and an answer for a requester that is gone is not a failure; logs extension faults, hides no refusal: `fallback-owner.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('o.current.sealed(p,f.pluginId,f.instanceId)||Sg(y)||(con', 'o.current.sealed(p,f.pluginId,f.instanceId)||Sg(y)||y?.message==="extension.requester-retired"||(con')
swap('function mGn(t,e){return gR(t.presentation,e.presentation)&&pGn(t.source,e.mounted,e.primary,e.spawned)}',
     'function mGn(t,e){const m=(a,b)=>{if(!a||!b||a.document!==null)return a;const i=globalThis.__semioFirst?.get(JSON.stringify([a.pluginId,a.appId,a.sessionInstanceId]));return i&&gR(i,b)&&gR(a,{...b,document:null})?b:a};return gR(m(t.presentation,e.presentation),e.presentation)&&pGn(m(t.source,e.mounted),e.mounted,e.primary,e.spawned)}')
swap('return{pluginId:t.pluginId,appId:t.app.id,controllerId:t.app.controllerId,sessionInstanceId:t.instanceId,document:r===void 0?null:{runtimeKey:r.runtimeKey,clientInstanceId:r.clientInstanceId,scope:r.scope==null?null:{...r.scope}}}}',
     'const q={pluginId:t.pluginId,appId:t.app.id,controllerId:t.app.controllerId,sessionInstanceId:t.instanceId,document:r===void 0?null:{runtimeKey:r.runtimeKey,clientInstanceId:r.clientInstanceId,scope:r.scope==null?null:{...r.scope}}};if(q.document){const f=globalThis.__semioFirst??=new Map,k=JSON.stringify([q.pluginId,q.appId,q.sessionInstanceId]);f.has(k)||f.set(k,q)}return q}')
swap('f.code!=="extension.request-cancelled"&&hj(', 'console.warn("[os-shell] extension fault "+n+" "+r+" "+f.code+": "+f.message),f.code!=="extension.request-cancelled"&&hj(')
open(shell, "w").write(text)

# 🎥️ The app's unplaced camera over a framed drawing is framed again (patch 41).
text = open(shell).read()
swap('(this.framed&&ew(this.camera,this.framed.camera)?this.framed.request:null)', '(this.framed?ew(this.camera,this.framed.camera)?this.framed.request:ew(this.camera,{x:0,y:0,zoom:1})?e??null:null:null)')
swap('updateCamera(e){this.camera=e}', 'updateCamera(e){this.camera=e,this.framed&&ew(e,{x:0,y:0,zoom:1})&&this.syncFraming()}')
open(shell, "w").write(text)

# 🔁️ Patch 42 in the bundle: a passing refusal of an evaluation step is dispatched again with doubling waits (the bundle only logs the last one).
text = open(shell).read()
swap('return s.schedule(()=>{o(),r(t,e).catch(a=>console.error(`scheduled dispatch of "${t}" failed`,a))},n)',
     'return s.schedule(()=>{o();const l=c=>r(t,e).catch(a=>{if(/^flowEval/.test(t)&&c<8&&/before any capacity was measured|rejected a stale immutable document root/.test(String(a))){s.schedule(()=>l(c+1),Math.min(4000,250*2**c));return}console.error(`scheduled dispatch of "${t}" failed`,a)});l(0)},n)')
open(shell, "w").write(text)

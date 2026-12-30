"""🧳️ The custody rule of patch 56 as a shell-bundle edit on a site that carries the earlier form (fallback-refused-turns.py): a call holds
every turn's host effects as the turn arrives and every failing exit hands the unpublished ones to the actor's sink:
`fallback-custody.py <site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, re, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


def cut(start, end, new):
    global text
    assert text.count(start) == 1, (start, text.count(start))
    head = text.index(start)
    tail = text.index(end, head)
    assert tail - head < 1500, (start, tail - head)
    text = text[:head] + new + text[tail:]


cut("const rtK=new WeakMap;", "async function dp(t,e,n,r=!0){",
    "const rtP=new WeakSet;function rtRelease(r,e,o){const n=e.filter(s=>!rtP.has(s)&&!EVe(s));if(n.length===0)return;for(const s of n)rtP.add(s);"
    "try{if(!r.routeRefused)throw new Error(\"no sink for this actor\");r.routeRefused(n)}catch(s){console.warn(`[os-shell] ${n.length} host effect(s) of ${o} discarded: ${n.map(a=>a.tag).join(\", \")}`,s)}}")
cut("if(l!==null)throw rtKeep(Pw(l),a?.effects??[]);return a}", "finally{o.close()}}", "if(l!==null)throw Pw(l);return a}catch(a){rtRelease(s,[...o.held??[]],o.label),o.held?.clear();throw a}")
swap("if(rtF)throw rtKeep(rtF,n);", "if(rtF)throw rtF;")
swap('.catch(c=>{if(!MVe(c))throw c;const d=rtK.get(c)??[];rtK.delete(c);throw rtKeep(c,[...e.flatMap(f=>f.effects).filter(f=>!EVe(f)),...d])});', ';')
swap("accept(e){return this.router.accept(this,e)}", "hold(e){for(const n of e)EVe(n)||(this.held??=new Set).add(n)}accept(e){return this.hold(e),this.router.accept(this,e)}")
swap('fxn(Y).routeRefused=kept=>{const port=x.get(G)?.port.acquireTurn();try{o.publishBackgroundTurn(G,kept.filter(effect=>effect.tag!=="respond"),port??void 0,"job-completion",!1,Z)}finally{port?.release()}},',
     'fxn(Y).routeRefused=kept=>{Z.assertActive();const port=x.get(G)?.port.acquireTurn();try{o.publishBackgroundTurn(G,kept.filter(effect=>effect.tag!=="respond"),port??void 0,"job-completion",!1,Z)}finally{port?.release()}o.flushReservedJobDrives()},')
swap('he.filter(pe=>{if(pe.tag==="load-operation-document"){', 'he.filter(pe=>{rtP.add(pe);if(pe.tag==="load-operation-document"){')
swap("const ae=async ue=>{le.push(ue);const ve=await p(N,ue);le.push(...ve.turns),", "const ae=async ue=>{le.push(ue),ie.hold(ue.effects);const ve=await p(N,ue);le.push(...ve.turns),ie.hold(ve.turns.flatMap(pe=>pe.effects)),")
swap('turn:async ee=>{const Z=await f(L,[...$,...ee?.events??[]],{commandPage:ee?.page,activation:B}),te=await p(N,Z),ie=[Z,...te.turns],',
     'turn:async ee=>{const Z=await f(L,[...$,...ee?.events??[]],{commandPage:ee?.page,activation:B}),tz=G?.hold(Z.effects),te=await p(N,Z),ie=[Z,...te.turns],ty=G?.hold(ie.flatMap(he=>he.effects)),')
swap("const q=await p(N,Y),$=[Y,...q.turns];", "z.hold(Y.effects);const q=await p(N,Y),$=[Y,...q.turns];")
natural = re.findall(r"const (\w+)=await f\((\w+),(\w+),\{commandPage:(\w+),activation:(\w+),lane:\"UserVisible\"\}\),(\w+)=await p\(N,\1\),(\w+)=\[\1,\.\.\.\6\.turns\],", text)
assert len(natural) == 1, natural
turn, *_ = natural[0]
owner = re.search(r'dp\(\w+,`natural-source#\$\{[^}]+\}:\$\{[^}]+\}`,(\w+)=>', text)
assert owner, "natural-source owner"
call = owner[1]
swap(f'{natural[0][5]}=await p(N,{turn}),{natural[0][6]}=[{turn},...{natural[0][5]}.turns],', f'tz={call}.hold({turn}.effects),{natural[0][5]}=await p(N,{turn}),{natural[0][6]}=[{turn},...{natural[0][5]}.turns],ty={call}.hold({natural[0][6]}.flatMap(he=>he.effects)),')
swap('v=async(S,C)=>C.uiPatches.length===0?{acknowledgements:[],turns:[]}:g(S,async()=>({acknowledgements:[],turns:await ISn(C,t2,E=>I(S,E))})),I=async(S,C)=>{',
     'v=async(S,C)=>C.uiPatches.length===0?{acknowledgements:[],turns:[]}:g(S,async()=>{const A=[];try{return{acknowledgements:[],turns:await ISn(C,t2,async E=>{const R=await I(S,E);return A.push(...R),R})}}catch(E){try{rtRelease(fxn(c(S)),A.flatMap(R=>R.effects),`ui-intake#${S}`)}catch(k){console.warn("[os-shell] ui intake effects discarded",k)}throw E}}),I=async(S,C)=>{')
open(shell, "w").write(text)

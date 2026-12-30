"""🔁️ Patch 60 as a bundle edit on a site carrying patch 48: a stopped flow host is replaced by a fresh engine by itself (bounded, then
the notice with Reload), and an import of a document the device already stores is refused: `fallback-recovery.py <site>`; then
`fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys


def edit(path, pairs):
    text = open(path).read()
    for old, new in pairs:
        assert text.count(old) == 1, (old, text.count(old))
        text = text.replace(old, new)
    open(path, "w").write(text)


[host] = [path for path in glob.glob(f"{sys.argv[1]}/assets/*.js") if "n.pumping=!0" in open(path).read()]
edit(host, [('console.error("[flow] the Flow host stopped",u,u&&u.stack)', 'console.error("[flow] the Flow host stopped",u,u&&u.stack),globalThis.dispatchEvent?.(new Event("semio:flow-host-stopped"))')])
[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
edit(shell, [
    ('flow:async()=>{const[t,e]=await Promise.all([q1(()=>import("./flow_core-COfxIV-g.js"),[],import.meta.url),',
     'flow:async(g=0)=>{const[t,e]=await Promise.all([q1(()=>import(g?`./flow_core-COfxIV-g.js?restart=${g}`:"./flow_core-COfxIV-g.js"),[],import.meta.url),'),
    ('let xC=null;async function fon(){return xC||(xC=sH().flow().then(',
     'let xC=null,semioFlowRestarts=0,semioFlowStops=[];globalThis.addEventListener?.("semio:flow-host-stopped",()=>{const t=Date.now();nD.clear(),semioFlowStops=semioFlowStops.filter(e=>t-e<6e4);if(semioFlowRestarts>=3||semioFlowStops.length>=3)return hj({kind:"surface",id:"*",code:"graph.host-stopped"});semioFlowStops.push(t),semioFlowRestarts+=1,xC=null,Mhn()});async function fon(){return xC||(xC=sH().flow(semioFlowRestarts).then('),
    ('he.kind==="extension"||he.id===t.surfaceId),[l,t.surfaceId])', 'he.kind==="extension"||he.id===t.surfaceId||he.id==="*"),[l,t.surfaceId])'),
    ('t.some(s=>s.code==="extension.missing")', 't.some(s=>s.code==="extension.missing"||s.code==="graph.host-stopped")'),
    ('documentTransferTasksRef:we}=t,wxO=(h,a,i)=>wxOpened(t,e.storage,h,a,i),',
     'documentTransferTasksRef:we}=t,wxO=(h,a,i)=>wxOpened(t,e.storage,h,a,i),wxK=i=>[...t.localCatalogRef.current.documents,...Nre(e.storage).bindings].some(x=>x.documentId===i),'),
    ('const wn=Are($Dn(', 'const{parent_document_id:wid}=await Te.handle.readAppDocumentIdentity(dt);if(wid&&wxK(wid))return await Te.handle.destroyApp(dt),nt=null,ke("import-already-stored",Le.name,"warning");const wn=Are($Dn('),
    ('"import-not-stored":{en:', '"import-already-stored":{en:"“{file}” is already stored on this device. Nothing was changed.",de:"„{file}“ ist bereits auf diesem Gerät gespeichert. Nichts wurde geändert."},"import-not-stored":{en:'),
])

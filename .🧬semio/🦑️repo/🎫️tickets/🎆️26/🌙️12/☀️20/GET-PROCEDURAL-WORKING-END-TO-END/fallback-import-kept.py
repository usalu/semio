"""📥️ Patch 48 as a shell-bundle edit, for a site whose shell is not rebuilt: an imported document is stored before it is reported
imported, the person is told when it could not be, and the document opened last is the one the next load restores:
`fallback-import-kept.py <site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('function ner({core:t}){',
     'async function wxImport(p){let s=!1;const h=async()=>s||(s=await p.publish());try{if(await p.keep(h)&&s)return"stored"}catch(e){s||p.signal.throwIfAborted(),p.report(e)}return await h()?"open-not-stored":"unpublished"}'
     'function wxRemember(t,e,n){const r=e?.replace(/[\\\\/]+$/u,""),s=o=>r!==void 0&&[`${r}/os/autosave/`,`${r}/os/local-documents/`].some(a=>o.startsWith(a));for(const o of Nre(t).bindings)o.documentId!==n.documentId&&o.pluginId===n.pluginId&&o.appId===n.appId&&s(o.folder.path)&&ZY(t,W4e(o.documentId));return ZY(t,gPn(n))}'
     'async function wxOpened(t,e,n,r,s){try{const{parent_document_id:o}=await n.readAppDocumentIdentity(s),a=t.localCatalogRef.current.documents.find(l=>l.documentId===o);a!==void 0&&wxRemember(e,t.localDataDir,{documentId:a.documentId,pluginId:n.pluginId,appId:r.id,folder:{kind:"path",path:Lw(a).path}})}catch(o){console.warn("[os-shell] opened document not remembered for the next load",o)}}'
     'function ner({core:t}){')
swap('documentTransferTasksRef:we}=t,Ie=ce,', 'documentTransferTasksRef:we}=t,wxO=(h,a,i)=>wxOpened(t,e.storage,h,a,i),Ie=ce,')
swap('"import-unreadable":{en:', '"import-not-stored":{en:"“{file}” is open but not stored on this device; it is gone after a reload. Export it to keep it.",de:"„{file}“ ist geöffnet, aber nicht auf diesem Gerät gespeichert; nach dem Neuladen ist es weg. Exportiere es, um es zu behalten."},"import-unreadable":{en:')
swap('if(lt=await ye({handle:Te.handle,app:Te.target.app,instanceId:nt,label:ut?.label,breadcrumb:ut?.breadcrumb},Be,rt),!lt)throw Be.signal.reason??new Error("import.publication-unavailable");ke("imported",Le.name,"info")}',
     'const wn=Are($Dn(Le.name.replace(/(\\.[^.]+)+$/u,""))??Le.name,t.localCatalogRef.current.documents),wh=t.sessionRef.current,wo=await wxImport({signal:Be.signal,publish:async()=>lt=await ye({handle:Te.handle,app:Te.target.app,instanceId:dt,label:ut?.label,breadcrumb:ut?.breadcrumb},Be,rt),keep:wp=>$e({handle:Te.handle,app:Te.target.app},dt,wn,Be,wh,()=>!t.pluginOpInFlightRef.current.has(Te.handle.pluginId),wp),report:we=>console.warn(`[os-shell] ${Wf("import-not-stored")} ${Le.name}`,we)});if(wo==="unpublished")throw Be.signal.reason??new Error("import.publication-unavailable");wo==="stored"&&await wxO(Te.handle,Te.target.app,dt),ke(wo==="stored"?"imported":"import-not-stored",Le.name,wo==="stored"?"info":"warning")}')
swap('if(Dt===null)return $e(lt,Je,We,qe,rt,ut,pt);', 'if(Dt===null){const wk=await $e(lt,Je,We,qe,rt,ut,pt);return wk&&await wxO(lt.handle,lt.app,Je),wk}')
swap('keep:Je=>$e({handle:Le,app:We},Je,Be,nt,Ve,lt,qe=>ye({handle:Le,app:We,instanceId:Je,label:Be,breadcrumb:We.breadcrumb},nt,qe)),', 'keep:async Je=>{const wk=await $e({handle:Le,app:We},Je,Be,nt,Ve,lt,qe=>ye({handle:Le,app:We,instanceId:Je,label:Be,breadcrumb:We.breadcrumb},nt,qe));return wk&&await wxO(Le,We,Je),wk},')
swap('throw new Error("natural-file.kept-document-owner-mismatch");return Je=!0,ke("file-opened",Te.name,"info")}', 'throw new Error("natural-file.kept-document-owner-mismatch");return Je=!0,await wxO(Be,yt,kt.session.instanceId),ke("file-opened",Te.name,"info")}')
swap('throw new Error("natural-file.kept-open-refused");Je=!0,Le.progress(4,4),ke("file-opened",Te.name,"info")}', 'throw new Error("natural-file.kept-open-refused");Je=!0,Le.progress(4,4),await wxO(Be,yt,nt),ke("file-opened",Te.name,"info")}')
open(shell, "w").write(text)

"""📼️ Trace folder ownership in an isolated copy of the timed Pages candidate."""

import os
import shutil
import sys
from pathlib import Path


def transform(source, target, changes):
    text = source.read_text()
    for before, after in changes:
        if text.count(before) != 1:
            raise ValueError(f"Trace seam changed in {source.name}: {before}")
        text = text.replace(before, after)
    staging = target.with_suffix(".trace-tmp")
    staging.write_text(text)
    staging.replace(target)


source, target = map(Path, sys.argv[1:])
if not target.exists():
    shutil.copytree(source, target, copy_function=os.link)
worker = "assets/entry-BMmsSpgm.js"
shell = "assets/chunk-DxqaPuWm.js"
trace = '''function remodelFolderTrace(event,t,fields={}){
console.log("semio.folder "+JSON.stringify({at:Date.now(),event,client:t.openClientInstanceId,...fields}));
}function remodelArchiveSummary(bytes){
if(bytes==null)return null;
let checksum=2166136261;
for(const byte of bytes)checksum=Math.imul(checksum^byte,16777619);
return [bytes.length,checksum>>>0];
}'''
transform(source / worker, target / worker, [
    ("async function E_(t,e){try{const n=t.folderArchive,r=await ff(t,e);", trace +
        'async function E_(t,e){try{const n=t.folderArchive,r=await ff(t,e);remodelFolderTrace("read",t,{status:r.status,superseded:t.folderArchive!==n});'),
    ('if(!s&&t.facetBacklog.length===0&&pf(t)){ae(t,{writeFailure:{code:"external-divergence"}});return}',
        'remodelFolderTrace("compare",t,{same:s,bootstrapped:t.folderBootstrapped,unacknowledged:pf(t),pending:t.pendingMutations.length,backlog:t.facetBacklog.length,held:remodelArchiveSummary(t.folderArchive),stored:remodelArchiveSummary(i)});if(!s&&t.facetBacklog.length===0&&pf(t)){remodelFolderTrace("diverged",t);ae(t,{writeFailure:{code:"external-divergence"}});return}'),
    ('if(!i.ok)throw new Error(`folder backbone write failed (${i.status})`);',
        'remodelFolderTrace("put",t,{status:i.status,held:remodelArchiveSummary(t.folderArchive),offered:remodelArchiveSummary(r),pending:t.pendingMutations.length});if(!i.ok)throw new Error(`folder backbone write failed (${i.status})`);'),
    ('hf().watch(uf(e.path,t.config.documentId),()=>{t.revalidateFolder()})',
        'hf().watch(uf(e.path,t.config.documentId),()=>{remodelFolderTrace("changed",t);t.revalidateFolder()})'),
])
transform(source / shell, target / shell, [
    ('send:Ie=>{!le()||a.current!==ue||fbn(Ie)!=="remote-ingest-receipt"',
        'send:Ie=>{if(le()&&a.current===ue)console.log("semio.folder "+JSON.stringify({at:Date.now(),event:"publication",client:re.clientInstanceId,kind:hae(Ie).kind,bytes:Ie.byteLength}));!le()||a.current!==ue||fbn(Ie)!=="remote-ingest-receipt"'),
    ('re.persistence.ingested(de.receive({runtimeKey:ie,clientInstanceId:re.clientInstanceId,scope:re.scope??null},he))',
        '(console.log("semio.folder "+JSON.stringify({at:Date.now(),event:"ingested",client:re.clientInstanceId,kind:hae(he).kind,bytes:he.byteLength})),re.persistence.ingested(de.receive({runtimeKey:ie,clientInstanceId:re.clientInstanceId,scope:re.scope??null},he)))'),
    ('else if(k.kind==="documentBackbone")n(b,w,k.message);',
        'else if(k.kind==="documentBackbone"){if(w.scope===undefined&&localStorage.getItem("SEMIO_TEST_FOLDER_ONLY")==="1")console.log("semio.folder "+JSON.stringify({at:Date.now(),event:"held-ingress-control",client:w.clientInstanceId,bytes:k.message.byteLength}));else n(b,w,k.message);}'),
    ('return w.plugin.mergeAppDocumentArchive(w.session.instanceId,O)',
        'const outcome=await w.plugin.mergeAppDocumentArchive(w.session.instanceId,O);console.log("semio.folder "+JSON.stringify({at:Date.now(),event:"merge",client:w.clientInstanceId,outcome}));return outcome;'),
    ('R=await w.readBack.archive(_,M,{...a(w.plugin,w.session,M,w.cancel?.signal),merge:A,cancelled:bT,detach:N});',
        'R=await w.readBack.archive(_,M,{...a(w.plugin,w.session,M,w.cancel?.signal),merge:A,cancelled:bT,detach:N});console.log("semio.folder "+JSON.stringify({at:Date.now(),event:"read-back",client:w.clientInstanceId,outcome:R}));'),
])

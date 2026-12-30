import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const file='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx';
const source=readFileSync(file,'utf8');const start=source.indexOf('  const saveNaturalFile = async ():'),end=source.indexOf('  const settleProgramRetirements =',start);
assert.ok(start>=0&&end>start,'save source anchors');
const code=new Bun.Transpiler({loader:'tsx'}).transformSync(source.slice(start,end));
for(const scenario of ['track','finish','normal']) {
 let attempts=0,finished=0;const notices:string[]=[];const transferInFlightRef={current:false};
 const handle={};const target={pluginId:'plugin',instanceId:3,app:{id:'app'}};const owned={handle,target};
 const core={loadedPluginsRef:{current:[{handle}]},sealedInstancesRef:{current:{sealed:()=>false}},pluginOpInFlightRef:{current:new Set()},historyStore:{get:()=>null},localCatalogRef:{current:{documents:[]}},openDocumentSessionsRef:{current:new Map()}};
 const trackDocumentTransfer=()=>{if(scenario==='track'&&attempts===1)throw Error('track failed');return {signal:new AbortController().signal,finish:()=>{finished++;if(scenario==='finish'&&attempts===1)throw Error('finish failed')}}};
 const deps={SAVE_STALLED_MESSAGE:"save-stalled",documentTransferTarget:()=>owned,core,programTimeTravelActiveV1:()=>false,naturalFileFormatV1:()=>null,naturalFileSaveNameV1:()=>'',declaredNaturalMediaFileExportV1:()=>null,transferInFlightRef,beginDocumentTransferV1:(ref:any)=>{if(ref.current)return false;ref.current=true;attempts++;return true},trackDocumentTransfer,notifyDocumentTransfer:(notice:string)=>notices.push(notice),documentTransferNoticeCodeV1:(v:string)=>v,browserDocumentSaveRefusedV1:()=>false,console:{error:()=>{}}};
 const run=new Function(...Object.keys(deps),code+'\nreturn saveNaturalFile;')(...Object.values(deps));
 await run().catch(()=>{});
 assert.equal(transferInFlightRef.current,false,scenario+' release after first attempt');
 await run().catch(()=>{});
 assert.equal(transferInFlightRef.current,false,scenario+' release after retry');
 assert.equal(attempts,2,scenario+' retry admitted');
 assert.equal(finished,scenario==='track'?1:2,scenario+' finish once per created task');
 assert.deepEqual(notices,scenario==='track'?['file-save-failed']:['file-save-failed','file-save-failed']);
}
console.log('actual Save source: track and finish exceptions release claim and admit retry');

for(const scenario of ['success','cancelled']) {
 const events:string[]=[], notices:string[]=[];const abort=new AbortController();if(scenario==='cancelled')abort.abort();const transferInFlightRef={current:false};
 const handle={};const target={pluginId:'plugin',instanceId:3,app:{id:'app',windowKinds:[]}};const entry={plugin:handle,session:target,documentId:'doc'};
 const core={loadedPluginsRef:{current:[{handle}]},sealedInstancesRef:{current:{sealed:()=>false}},pluginOpInFlightRef:{current:new Set()},historyStore:{get:()=>null},localCatalogRef:{current:{documents:[]}},openDocumentSessionsRef:{current:new Map([['doc',entry]])},sessionRef:{current:target},documentAttachmentLane:()=>({drain:async()=>events.push('drain')}),treeWindowSchedulerRef:{current:{deferResourceContinuations:()=>{events.push('defer');return ()=>events.push('release')}}}};
 const task={signal:abort.signal,progress:()=>{},cancel:()=>abort.abort(),finish:()=>events.push('finish')};
 const deps={parsePanelState:()=>null,SAVE_STALLED_MESSAGE:'save-stalled',documentTransferTarget:()=>({handle,target}),core,programTimeTravelActiveV1:()=>false,naturalFileFormatV1:()=>({extension:'pdf',mediaType:'application/pdf'}),naturalFileSaveNameV1:()=> 'file.pdf',declaredNaturalMediaFileExportV1:()=>({}),transferInFlightRef,beginDocumentTransferV1:(r:any)=>{r.current=true;return true},trackDocumentTransfer:()=>task,notifyDocumentTransfer:(v:string)=>notices.push(v),documentTransferNoticeCodeV1:(v:string)=>v,browserDocumentSaveRefusedV1:()=>false,console:{error:(...a:any[])=>events.push('ERROR '+String(a.at(-1)))},settleWithinSilenceV1:async(f:any)=>f({step:()=>{},hold:(x:any)=>x}),saveNewestRevisionV1:async(f:any)=>f(),persistAttachedProgramDocument:async()=>({expected:new Uint8Array([1]),heldArchive:()=>true,entry,runtimeKey:'doc'}),readOwnedDocumentArchiveV1:async()=>{events.push('verify');return new Uint8Array([1])},sameLocalDocumentArchiveV1:()=>true,deliverNaturalMediaFileV1:async(f:any)=>f(),downloadDeclaredMediaFileV1:async(o:any)=>{events.push('delivery');await o.beforeDelivery();return true},shellSegmentedDownloadSinkFactory:()=>{},noteDocumentSavedV1:()=>events.push('saved')};
 const run=new Function(...Object.keys(deps),code+'\nreturn saveNaturalFile;')(...Object.values(deps));await run();
 assert.equal(transferInFlightRef.current,false,scenario+' release');
 assert.deepEqual(notices,[scenario==='success'?'file-saved':'file-save-cancelled'], JSON.stringify(events));
 assert.deepEqual(events.filter(x=>!x.startsWith('ERROR ')),scenario==='success'?['drain','defer','delivery','verify','release','saved','finish']:['finish']);
}
console.log('actual Save source: success staging and pre-aborted cancellation preserved');

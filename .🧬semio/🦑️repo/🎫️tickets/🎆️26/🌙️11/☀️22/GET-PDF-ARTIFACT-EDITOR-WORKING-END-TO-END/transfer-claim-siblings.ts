import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const file='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx';
const source=readFileSync(file,'utf8');
const sections=[
 ['archive','  core.openArchiveDocumentRef.current =','  const importDocumentArchiveOnce =','core.openArchiveDocumentRef.current'],
 ['persist','  core.persistProgramDocumentRef.current =','  /** 📤️ Downloads one declared output','core.persistProgramDocumentRef.current'],
 ['media','  const exportMediaFile =','  const saveNaturalFile =','exportMediaFile'],
 ['kept','  const openKeptFile =','  /** 🆕️ Replaces the pinned program','openKeptFile'],
 ['new','  const newDocument =','  /** 📂️ Opens an imported natural file','newDocument']
] as const;
for(const [name,start,end,result] of sections) for(const fault of ['track','finish','normal']) {
 const i=source.indexOf(start),j=source.indexOf(end,i+start.length);assert.ok(i>=0&&j>i,name);
 const code=new Bun.Transpiler({loader:'tsx'}).transformSync(source.slice(i,j));
 let attempts=0,finished=0; const ref={current:false};const abort=new AbortController();const handle={pluginId:'plugin',createApp:async()=>42,destroyApp:async()=>{}};
 const target={pluginId:'plugin',instanceId:3,app:{id:'app'}};const core={openArchiveDocumentRef:{current:null},persistProgramDocumentRef:{current:null},sessionRef:{current:target},loadedPluginsRef:{current:[{handle}]},pluginOpInFlightRef:{current:new Set()},localCatalogRef:{current:{documents:[]}}};
 const task=()=>{if(fault==='track'&&attempts===1)throw Error('track failed');return {signal:abort.signal,progress:()=>{},cancel:()=>{},finish:()=>{finished++;if(fault==='finish'&&attempts===1)throw Error('finish failed')}}};
 const deps={core,transferInFlightRef:ref,beginDocumentTransferV1:(r:any)=>{if(r.current)return false;r.current=true;attempts++;return true},trackDocumentTransfer:task,openArchiveAsNewDocument:async()=>false,persistProgramDocument:async()=>{},declaredMediaFileExportV1:()=>({filename:'file'}),downloadDeclaredMediaFileV1:async()=>false,shellSegmentedDownloadSinkFactory:()=>{},notifyDocumentTransfer:()=>{},documentTransferNoticeCodeV1:(v:string)=>v,documentTransferTarget:()=>({handle,target}),noteDocumentShownV1:()=>{},publishOpenedProgram:async()=>true,presentPageTitleV1:()=>{},document:{},settleProgramRetirements:async()=>{throw Error('no open')},console:{warn:()=>{},error:()=>{}}};
 const run=new Function(...Object.keys(deps),code+'\nreturn '+result+';')(...Object.values(deps));
 const invoke=()=>name==='archive'?run({handle,app:{id:'app'},archive:{},name:'x'}):name==='persist'?run({name:'x',handle,session:target},abort.signal):name==='media'?run(target,()=>true,'save'):name==='kept'?run({name:'x',surface:{pluginId:'plugin',appId:'app'}},abort.signal):run();
 await invoke().catch(()=>{});assert.equal(ref.current,false,name+' '+fault+' releases');
 await invoke().catch(()=>{});assert.equal(ref.current,false,name+' '+fault+' retry releases');
 assert.equal(attempts,2,name+' '+fault+' retry admitted');assert.equal(finished,fault==='track'?1:2,name+' '+fault+' exactly once per task');
}
console.log('five exact sibling flows: track, finish and normal retries release claims');

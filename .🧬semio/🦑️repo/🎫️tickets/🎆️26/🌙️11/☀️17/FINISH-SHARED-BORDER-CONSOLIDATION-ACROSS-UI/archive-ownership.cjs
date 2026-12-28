const ts=require("typescript"),fs=require("fs"),assert=require("node:assert/strict");
const [source,fixture]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🧪️tests/archive-ownership.json"].map(f=>fs.readFileSync(f,"utf8"));
const start=source.indexOf("  const importDocumentArchive ="),end=source.indexOf("  const keepProgramDocument =",start);
assert(start>0&&end>start);
const js=ts.transpileModule(source.slice(start,end),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
async function check({case:id,accepted,attempts,destroy=0,release=0}){
 let active=true,tries=0,receipts=0,destroyed=0,released=0,finished=0,published=false,retry;
 const abort=new AbortController(),session={pluginId:"p",app:{id:"a"},instanceId:3},target={...session,instanceId:4};
 const handle={pluginId:"p",createApp:async()=>8,destroyApp:async()=>{destroyed++},copyAppDocumentArchive:async()=>{
 if(id==="retired-copy")active=false;
 if(id==="cancel-copy")abort.abort();
 }};
 const file={name:"model.archive"},transferInFlightRef={current:id==="busy"};
 const ports={session,core:{sessionRef:{current:session},loadedPluginsRef:{current:[{handle}]},pluginOpInFlightRef:{current:new Set()}},
 documentTransferTarget:()=>id==="no-document"?null:{target,handle},transferInFlightRef,currentOwner:owner=>active&&owner===target,
 beginDocumentTransferV1:ref=>!ref.current&&(ref.current=true),requestFileSelectionV1:async()=>{active=false;return [file]},
 DOCUMENT_ARCHIVE_FILE_EXTENSION:"",DOCUMENT_ARCHIVE_MEDIA_TYPE:"",trackDocumentTransfer:()=>{tries++;return {signal:abort.signal,finish:()=>finished++}},
 notifyDocumentTransfer:(code,name,kind,action)=>{if(action)retry=action},documentTransferNoticeCodeV1:String,
 openPortableArchiveBlobV1:async()=>{if(id==="read-failed")throw Error();return {archive:{}}},decodeDocumentArchiveBytes:x=>x,
 archiveExcessV1:()=>id==="excess"?1:null,tellDocumentTooLargeV1:()=>{},uiLocaleRef:{},showTransientNoticeRef:{},
 archiveDeclaresByteFilesV1:()=>false,restoreArchiveByteFilesV1:async()=>({release:async()=>{released++}}),archiveByteFileStoreV1:()=>({}),
 crypto:require("node:crypto"),spacePrograms:[],publishOpenedProgram:async()=>published=id!=="publish-failed"&&(id!=="retry"||tries===2),
 shellBrowserDocumentsV1:()=>true,readViteSEnv:()=>"",localDataDir:null,keepImportedProgramV1:async()=>id!=="keep-failed",
 successorOf:(_,owner)=>owner,console:{warn:()=>{},error:console.error}};
 const api=Function(...Object.keys(ports),js+";return {importDocumentArchive,importDocumentArchiveFile}")( ...Object.values(ports));
 const result=id==="retired-picker"?await api.importDocumentArchive():await api.importDocumentArchiveFile(file,()=>{assert(published);receipts++});
 if(id==="retry"){assert.equal(result,false);assert.equal(receipts,0);assert(retry.available());await retry.retry();await new Promise(r=>setImmediate(r))}
 else if(id!=="retired-picker")assert.equal(result,accepted);
 assert.deepEqual([tries,finished,receipts,destroyed,released,transferInFlightRef.current],[attempts,attempts,Number(accepted),destroy,release,id==="busy"]);
}
(async()=>{for(const row of JSON.parse(fixture))try{await check(row);console.log("Passed",row.case)}catch(e){process.exitCode=1;console.log("Failed",row.case,e.message.slice(0,95))}})();

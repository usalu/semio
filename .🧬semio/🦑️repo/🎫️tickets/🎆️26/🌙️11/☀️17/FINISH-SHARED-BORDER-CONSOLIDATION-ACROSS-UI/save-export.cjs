const fs=require("fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [open,entry,offer,fixture]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🧪️tests/owners.json"].map(f=>fs.readFileSync(f,"utf8"));
const js=source=>ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
const api={};
Function("require","exports",js(offer))(()=>({localizedLabelTextV1:(labels,locale)=>labels[locale]}),api);
const part=open.slice(open.indexOf("const archiveBytes = encodeSavableArchiveV1"),open.indexOf("worker.postMessage({ wire }, [wire.buffer]);",open.indexOf("const archiveBytes = encodeSavableArchiveV1"))+"worker.postMessage({ wire }, [wire.buffer]);".length);
const bind=entry.split("useOpenDocument({")[1].split(" });")[0];
for(const {case:id,writes,exports:count} of JSON.parse(fixture)){
 let saved=0,exported=0,action;
 const core={documentTransferRef:{current:{saveNaturalFile:()=>exported++}}};
 const exportContent=Function("core",js("const setup={"+bind.split(",").find(x=>x.includes("exportContent"))+"};")+"return setup.exportContent")(core);
 assert.equal(typeof exportContent,"function");
 const session={pluginId:"p",instanceId:7,app:{id:"a"}},entryState={session},sessions=new Map([["active",entryState]]);
 let current=session;
 const ports={...api,archive:{},encodeSavableArchiveV1:()=>id==="within-limit"?new Uint8Array(4):null,entry:entryState,runtimeKey:"active",openDocumentSessionsRef:{current:sessions},
 uiLocaleRef:{current:"de"},showTransientNoticeRef:{current:(_msg,_kind,_code,offer)=>action=offer},naturalFileFormatV1:()=>"svg",archiveExcessV1:()=>({}),documentTooLargeReasonV1:()=>"",saveFailureTextV1:()=>"",
 contentExportTarget:{current:{resolveSyncTargetSession:()=>current,exportContent}},persistToFolder:true,filling:{due:()=>null},worker:{postMessage:()=>saved++},encodeBackboneWorkerRequest:()=>new Uint8Array(4)};
 Function(...Object.keys(ports),js(part))(...Object.values(ports));
 if(id==="closed")sessions.clear();
 if(id==="other-app")current={...session,app:{id:"b"}};
 if(id==="other-plugin")current={...session,pluginId:"other"};
 if(id==="other-instance")current={...session,instanceId:8};
 if(!writes){assert.equal(action.label,"Inhalt exportieren");assert.equal(action.available(),!!count);action.run()}
 assert.deepEqual([saved,exported],[writes,count]);
 console.log("Passed",id);
}

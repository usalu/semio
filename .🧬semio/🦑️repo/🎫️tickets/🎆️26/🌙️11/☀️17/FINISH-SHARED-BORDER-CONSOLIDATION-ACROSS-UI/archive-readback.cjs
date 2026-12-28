const ts=require("typescript"),fs=require("fs"),assert=require("node:assert/strict");
const [source,fixture]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🧪️tests/readback.json"].map(f=>fs.readFileSync(f,"utf8"));
const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
const api={};
Function("require","exports",js)(()=>({decodeArchiveByteFileReferencesV1:value=>value}),api);
async function check({case:id,events,failure}){
 const signal=new AbortController(),actual=[],attached=id==="attached"||id==="missing-reference";
 const app={id:"app",commands:attached?[{args:[{id:"fileReferenceAbove"}]}]:[]};
 const archive={members:[]},refs=[{id:"texture"}];
 const handle={
 createApp:async appId=>{actual.push("create");assert.equal(appId,app.id);if(id==="cancelled-create")signal.abort();return 5},
 destroyApp:async n=>{assert.equal(n,5);actual.push("destroy")},
 loadAppDocumentArchive:id==="no-reader"?undefined:async(n,value,s)=>{actual.push("load");assert.equal(n,5);assert.equal(value,archive);assert.equal(s,signal.signal);if(id==="rejected")throw Error("refusal");if(id==="cancelled")signal.abort()},
 readDecodedState:async n=>{actual.push("read");assert.equal(n,5);if(id==="missing-reference")throw Error("reference");return refs}
 };
 assert.equal(api.archiveDeclaresByteFilesV1(app),attached);
 let err;
 try{const rows=await api.inspectPortableArchiveV1(handle,app,archive,{signal:signal.signal});assert.deepEqual(rows,attached?refs:[])}catch(e){err=e}
 assert.deepEqual(actual,events);
 if(!failure)assert.ifError(err);
 if(failure==="reader")assert(err instanceof api.PortableArchiveReadbackErrorV1);
 if(failure==="cancel")assert.equal(err,signal.signal.reason);
 if(failure==="reference")assert.equal(err.message,"reference");
 if(failure==="unavailable")assert.match(err.message,/unavailable/);
}
(async()=>{for(const row of JSON.parse(fixture))try{await check(row);console.log("Passed",row.case)}catch(e){process.exitCode=1;console.log("Failed",row.case,e.message.slice(0,100))}})();

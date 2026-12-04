import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),base="🧰️framework/🛍️products/🦑️repo/🔨️modules";
const from=path=>import(pathToFileURL(join(root,base,path)).href);
const {fleetStoreOfReaderV1,readFleetBacklogV1}=await from("📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts");
const {readBacklogV1,readTicketActivityV1}=await from("🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts");
const executable=process.argv[2],context={root,environment:{...process.env,...executable?{SEMIO_FLEET_NATIVE_READER:executable}:{}},language:"en",now:Date.now},store=await fleetStoreOfReaderV1(context);
if(store===undefined)throw Error("fleet store unavailable");
const sample=async(id,p)=>{const began=performance.now();try{const result=await p();console.log(JSON.stringify({id,ms:Math.round(performance.now()-began),...result}));}catch(error){console.log(JSON.stringify({id,ms:Math.round(performance.now()-began),error:String(error)}));}};
const timeout=()=>AbortSignal.timeout(20000);
if(process.argv[3]==="pipeline"){
 for(let i=0;i<3;i++)await sample("backlog",async()=>{const result=await readFleetBacklogV1({...context,signal:timeout()});return{over:result.backlog?.over.length??0,findings:result.backlog?.toolOutput.length??0};});
}else{
 await sample("lag",async()=>{const result=await readBacklogV1(store,timeout());return{origins:result.behind.length,largest:result.behind[0]?.events,count:result.tail.length};});
 await sample("activity",async()=>{const result=await readTicketActivityV1(store,Date.now()-86400000,timeout());return{paths:result.length};});
}

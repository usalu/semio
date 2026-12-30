import {reconcileFlowReceiptOutputsV1} from "./flow-forward-receipt";

const env={...process.env,SEMIO_BUILD_MODE:"release"};delete env.SEMIO_RUN_ID;delete env.SEMIO_RUN_DIRECTORY;
const stop=new AbortController(),cancel=()=>stop.abort();process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
async function run(args:string[]):Promise<string>{
 const child=Bun.spawn(args,{cwd:process.cwd(),env,stdin:"ignore",stdout:"pipe",stderr:"inherit",signal:stop.signal});
 const decoder=new TextDecoder(),reader=child.stdout.getReader();let pending="",receipt="";
 try{for(;;){const {done,value}=await reader.read();if(done)break;const chunk=decoder.decode(value,{stream:true});process.stdout.write(chunk);pending+=chunk;let end:number;while((end=pending.indexOf("\n"))>=0){const line=pending.slice(0,end);pending=pending.slice(end+1);if(line.startsWith("FLOW_CONTENT_RECEIPT ")){receipt+=line+"\n";if(receipt.length>1_000_000)throw Error("Flow receipt output exceeded bound")}}if(pending.length>1_000_000)throw Error("Flow output line exceeded bound")}pending+=decoder.decode();if(pending.startsWith("FLOW_CONTENT_RECEIPT "))receipt+=pending+"\n";if(receipt.length>1_000_000)throw Error("Flow receipt output exceeded bound");if(await child.exited!==0)throw Error("Flow command failed");return receipt}finally{reader.releaseLock();if(child.exitCode===null)child.kill()}
}
try{
 if(process.argv.length!==2)throw Error("No arguments accepted");
 const producer=await run(["repo","./📜️script.ts","dev","browser-tools","flow-browser","--receipt"]);
 const acceptance=await run(["repo","run","semio-framework-os-flow-browser-package:test-browser-acceptance","--configuration=release","--exclude-dependencies","--skip-cache","--language=en"]);
 const receipt=reconcileFlowReceiptOutputsV1(producer,acceptance);console.log("FLOW_ACCEPTED_CONTENT_SHA256 "+receipt.sha256);
}finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel)}

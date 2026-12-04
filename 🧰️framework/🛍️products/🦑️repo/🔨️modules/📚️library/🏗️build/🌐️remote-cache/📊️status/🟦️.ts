import {observeRemoteCacheStatusV1} from "./📥️observation/🟦️.ts";
import limits from "./🔣️observation.json" with {type:"json"};

/** 📨️ Obtains redacted observations using the credentialed transport for the calling checkout. */
async function main():Promise<void>{
 if(process.argv.length!==2)throw Error("Closed remote-cache observation invocation required");
 const root=process.cwd();
 const {buildBackendIdsV1}=await import("../../🔌️backends/🟦️.ts");
 const {loadBuildBackendV1}=await import("../../🔌️backends/🚚️loading/🟦️.ts");
 const result=await observeRemoteCacheStatusV1({root,environment:process.env,signal:new AbortController().signal,progress:async()=>{},tools:()=>Promise.all(buildBackendIdsV1().map(async id=>(await loadBuildBackendV1(id)).remoteCache()))});
 const document=JSON.stringify(result);
 if(new TextEncoder().encode(document).length>limits.maximumFrameBytes)throw Error("Remote-cache observation exceeded its bound");
 process.stdout.write(document+"\n");
}

await main().catch(()=>{console.error("Remote-cache observation failed / Remote-Cache-Beobachtung fehlgeschlagen");process.exitCode=1;});

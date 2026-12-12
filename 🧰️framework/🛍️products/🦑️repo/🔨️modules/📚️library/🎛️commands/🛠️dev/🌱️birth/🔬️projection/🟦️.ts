/** 🧭️ Reports workspace projection only for a valid challenge and the exact registered frontend. */
export function workspaceProjectionRecordV1(environment:Readonly<Record<string,string|undefined>>,registered:string|undefined){
 const nonce=environment.SEMIO_BROWSER_PROJECTION_CHALLENGE,toolRepo=environment.SEMIO_TOOL_REPO,sourceMaterializer=environment.SEMIO_NATIVE_SOURCE_MATERIALIZER;
 if(!nonce||!/^[a-f0-9]{64}$/u.test(nonce)||!toolRepo||toolRepo!==sourceMaterializer||toolRepo!==registered)throw Error("Exact registered workspace projection required");
 return Object.freeze({version:1,kind:"workspace-materializer-child",pid:process.pid,nonce,toolRepo,sourceMaterializer});
}

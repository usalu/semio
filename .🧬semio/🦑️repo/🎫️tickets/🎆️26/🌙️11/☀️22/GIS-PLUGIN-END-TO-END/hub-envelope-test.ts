import {join} from "node:path";
import {fileURLToPath} from "node:url";
const root=process.cwd();
const {receiveOrOpenScriptProcessInvocationV1,scriptInvocationEnvironment,withIssuedResourceControlV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const {captureOwnedCommandResultV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts"));
await receiveOrOpenScriptProcessInvocationV1(process.env,"hub-envelope-law",async invocation=>withIssuedResourceControlV1(invocation,"hub-envelope-child",30000,async control=>{const result=await captureOwnedCommandResultV1(process.execPath,[fileURLToPath(new URL("./hub-envelope-child.ts",import.meta.url))],root,{control,env:scriptInvocationEnvironment(invocation,process.env),output:{maximumBytes:8192,maximumLines:20}});if(result.status!==0)throw Error(JSON.stringify(result));const value=JSON.parse(result.stdout);if(value.parent!==process.pid||value.owner!==invocation.policy.owner)throw Error("child invocation mismatch");process.stdout.write(JSON.stringify({ok:true,parent:value.parent,owner:value.owner})+"\n")}));

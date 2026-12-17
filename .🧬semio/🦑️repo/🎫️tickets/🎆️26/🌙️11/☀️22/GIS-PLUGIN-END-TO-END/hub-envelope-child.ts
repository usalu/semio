import {join} from "node:path";
const root=process.env.SEMIO_TEST_RETAINED_ROOT;if(!root)throw Error("Retained root required");
const {receiveScriptProcessInvocation}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
await receiveScriptProcessInvocation(process.env,async invocation=>{process.stdout.write(JSON.stringify({parent:process.ppid,owner:invocation.policy.owner})+"\n")});

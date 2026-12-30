/** ✋️ The route of `repo run repo-mcp:install` through live's own functions, in their order: the plan, the step before the build (`ports.child`), the install step (`ports.install`). The invocation is an empty one, so whatever gets past the question about the hold fails right after it; nothing can be built. usage: bun install-hold-seam.ts <scratch checkout> */
import {join} from "node:path";
const root=process.argv[2]!,library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli"),lines:string[]=[],print=console.log;
console.log=(...words:unknown[])=>{lines.push(words.map(String).join(" "));};
const {readNativeRepoRecoveryPlanV1}=await import(join(library,"🟦️.ts")),{nativeRepoRecoveryPortsV1}=await import(join(library,"🔌️ports/🟦️.ts"));
const plan=readNativeRepoRecoveryPlanV1(root,["run","repo-mcp:install"]);print("plan:",JSON.stringify(plan).replaceAll(root,"<scratch>"));
const ports=await nativeRepoRecoveryPortsV1(plan),step=async(name:string,work:()=>Promise<unknown>)=>{
 const from=lines.length;let end:string;
 try{await work();end="ended quietly";}catch(error){end="error: "+String((error as Error).message??error).replaceAll(root,"<scratch>").slice(0,230);}
 print(`${name}: ${end}${lines.slice(from).map(line=>"\n     says: "+line.replaceAll(root,"<scratch>").slice(0,230)).join("")}`);
};
await step("before the build",()=>ports.child!(root,["run","repo-mcp:build"],{} as never,{} as never));
await step("install step    ",()=>ports.install!({root:plan.owner,repoRoot:root,invocation:Object.freeze({capabilities:Object.freeze({}),control:Object.freeze({publish(){},remainingMilliseconds(){return 60000;},signal:new AbortController().signal,yieldContinuation(){return Promise.resolve();}}),policy:Object.freeze({version:1,owner:"repo-mcp:install",maximumElapsedMilliseconds:60000})}) as never,control:{} as never}));

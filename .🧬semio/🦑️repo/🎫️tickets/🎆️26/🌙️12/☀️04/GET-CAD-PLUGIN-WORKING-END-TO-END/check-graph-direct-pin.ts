import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const build=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
for(const file of ["🏡️resident/🧪️tests/🌐️host/direct-pin.test.ts","🏡️resident/🧪️tests/🍎️launchd/🟦️.ts","🏡️resident/🧪️tests/🛡️client-kill/🟦️.ts","🏛️sealed/🚦️trampoline/🧪️tests/custody.test.ts"]){
 const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",resolve(build,file)],{cwd:root,stdout:"inherit",stderr:"inherit"});
 const code=await child.exited;if(code!==0)process.exitCode=code;
}

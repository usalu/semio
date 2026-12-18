import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const base=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests");
for(const file of ["🤝️handover-diagnostic/🟦️.test.ts","🤝️handover/🟦️.test.ts"]){const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",resolve(base,file)],{cwd:root,stdout:"inherit",stderr:"inherit"});const code=await child.exited;if(code!==0)process.exitCode=code;}

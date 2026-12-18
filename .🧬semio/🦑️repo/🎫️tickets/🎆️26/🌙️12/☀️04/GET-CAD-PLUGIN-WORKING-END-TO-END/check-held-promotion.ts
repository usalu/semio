import {mkdirSync,mkdtempSync,rmSync,rmdirSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(import.meta.dir,"🗑️generated");mkdirSync(root,{recursive:true});const out=mkdtempSync(join(root,"held-"));
try{const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🗂️store/🟦️.ts"),child=Bun.spawn([process.execPath,"test","--test-name-pattern","held.back|held back|expired ordinary capture|material live|held-back retry",file],{env:{...process.env,TMPDIR:out,TMP:out,TEMP:out},stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;}finally{rmSync(out,{recursive:true,force:true});try{rmdirSync(root);}catch{}}

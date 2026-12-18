import {mkdirSync,mkdtempSync,rmSync,rmdirSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(import.meta.dir,"🗑️generated");mkdirSync(root,{recursive:true});const out=mkdtempSync(join(root,"edge-"));
try{const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🟦️.ts"),child=Bun.spawn([process.execPath,"test","--test-name-pattern","owned workspace edge progress",file],{env:{...process.env,SEMIO_TEST_ARTIFACT_DIR:out},stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;}finally{rmSync(out,{recursive:true,force:true});try{rmdirSync(root);}catch{}}

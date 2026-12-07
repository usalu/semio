/** 🔬️ Reproduce the neutral scope tree with the independent fast-glob walker. */
import assert from "node:assert/strict";
import { mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync } from "node:fs";
import { dirname,join } from "node:path";
import { fileURLToPath } from "node:url";
import fg from "fast-glob";

const scope=JSON.parse(readFileSync(process.argv[2],"utf8"));
const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=mkdtempSync(join(ticket,"🗑️generated","scoped-oracle-"));
try {
 for(const entry of scope.before){
  const path=join(root,entry.path);
  if(entry.directory)mkdirSync(path,{recursive:true});
  else {mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"native source");}
 }
 const observe=()=>fg.sync(scope.scope+"/**/*",{cwd:root,onlyFiles:false,dot:true,stats:true,followSymbolicLinks:false})
  .map(entry=>({path:entry.path,directory:entry.stats.isDirectory()}))
  .sort((a,b)=>a.path<b.path?-1:Number(a.path>b.path));
 const before=observe();
 assert.deepEqual(before,scope.before);
 for(const step of scope.renames)renameSync(join(root,step.from),join(root,step.to));
 const after=observe();
 assert.deepEqual(after,scope.after);
 assert.ok(readdirSync(root).includes(scope.scope));
 assert.ok(!readdirSync(root).includes(scope.scope.toLowerCase()));
 console.log(JSON.stringify({before,after,aliases:["Source","source"]}));
} finally {rmSync(root,{recursive:true,force:true});}

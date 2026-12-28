import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
import {dirname} from "node:path";
import {parsePatch,applyPatch} from "diff";
const patch=readFileSync(new URL("🗑️generated/brep-direct-ingress-stack.patch",import.meta.url),"utf8");
const rows=parsePatch(patch).map(change=>{const path=change.newFileName,exists=existsSync(path),before=exists?readFileSync(path,"utf8"):"",after=applyPatch(before,change,{fuzzFactor:0});if(after===false||(!exists&&change.oldFileName!=="/dev/null"))throw Error(`changed target: ${path}`);return{path,exists,before,after}});
if(rows.length!==16||new Set(rows.map(row=>row.path)).size!==rows.length)throw Error("unexpected ingress batch scope");
for(const row of rows)if(row.exists&&readFileSync(row.path,"utf8")!==row.before)throw Error(`concurrent edit: ${row.path}`);
for(const row of rows.filter(row=>!row.exists)){mkdirSync(dirname(row.path),{recursive:true});writeFileSync(row.path,row.after,{flag:"wx"})}
for(const row of rows.filter(row=>row.exists)){if(readFileSync(row.path,"utf8")!==row.before)throw Error(`concurrent edit before write: ${row.path}`);writeFileSync(row.path,row.after)}
console.log(`applied ${rows.length} guarded unregistered ingress paths`);

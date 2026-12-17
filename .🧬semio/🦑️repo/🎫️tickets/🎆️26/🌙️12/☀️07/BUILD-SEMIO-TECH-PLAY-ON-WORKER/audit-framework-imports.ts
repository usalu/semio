import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,dirname,resolve,relative} from "node:path";
const root=process.cwd(),trees=["🧰️framework/🔨️modules/🏃️process","🧰️framework/🛍️products/🦑️repo/🔨️modules"],files=[];
function walk(p){for(const e of readdirSync(p,{withFileTypes:true})){if(e.name.startsWith(".")||["node_modules","target","dist","🧫️fixtures"].includes(e.name))continue;const q=join(p,e.name);if(e.isDirectory())walk(q);else if(/\.(?:tsx?|mjs|js)$/.test(e.name)&&!e.name.endsWith(".d.ts"))files.push(q);}}
for(const tree of trees)walk(join(root,tree));const engines={ts:new Bun.Transpiler({loader:"ts"}),tsx:new Bun.Transpiler({loader:"tsx"}),js:new Bun.Transpiler({loader:"js"})},missing=[],errors=[];
const exists=p=>{try{return statSync(p).isFile()}catch{return false}};
for(const file of files){let imports;try{const kind=file.endsWith(".tsx")?"tsx":file.endsWith(".ts")?"ts":"js";imports=engines[kind].scan(readFileSync(file,"utf8")).imports;}catch(e){errors.push({file:relative(root,file),error:String(e.message).slice(0,200)});continue;}for(const item of imports){if(!item.path.startsWith("."))continue;const dest=resolve(dirname(file),item.path),alternate=dest.endsWith(".js")?[dest.slice(0,-3)+".ts",dest.slice(0,-3)+".tsx"]:[];if(![dest,...alternate,dest+".ts",dest+".tsx",join(dest,"index.ts"),join(dest,"🟦️.ts")].some(exists))missing.push({file:relative(root,file),kind:item.kind,spec:item.path});}}
console.log(JSON.stringify({scanned:files.length,missing,errors},null,2));

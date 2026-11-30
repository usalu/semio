/** 🦀️ Lane H295: ships a stage as an overlay delta to one idle fleet worker and runs the land gate's `cargo check --tests` for the named crate there (the land gate skips a `#[path]` module of a test crate). Usage: `bun rust-check.ts <stage-dir> <crate>` with cwd = checkout.
 * @see ../H220/real-typecheck.ts */
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
const [stage,crate]=[resolve(process.argv[2]!),process.argv[3]!],root=process.cwd(),gate=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change");
const {rustFleetPortV1}=await import(join(gate,"🚦️gate","🟦️.ts"));
const {rustGraphV1}=await import(join(gate,"🟦️.ts"));
const tree=join(stage,"tree"),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const walk=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?walk(join(directory,entry.name)):[join(directory,entry.name)]);
const bytes=new Map<string,Uint8Array>(),entries=walk(tree).map(file=>relative(tree,file)).map(path=>{const data=new Uint8Array(readFileSync(join(tree,path)));bytes.set(path,data);return {path,op:"write" as const,base:existsSync(join(root,path))?sha(readFileSync(join(root,path))):null,after:sha(data),area:"proof"};});
const changeset={stage:{version:1 as const,id:"proof",lane:"H295",title:"",bases:Object.fromEntries(entries.map(entry=>[entry.path,entry.base])),deletes:[]},entries,bytes};
const port=rustFleetPortV1(root,process.env,rustGraphV1(root),{});
const began=Date.now();
const done=await port({group:{id:0,crates:[crate],jobs:1},phase:"check",changeset,language:"en"} as never);
console.log(JSON.stringify({...done,tail:(done as {tail?:string}).tail?.slice(-3000),seconds:(Date.now()-began)/1000},null,1));
process.exit(0);

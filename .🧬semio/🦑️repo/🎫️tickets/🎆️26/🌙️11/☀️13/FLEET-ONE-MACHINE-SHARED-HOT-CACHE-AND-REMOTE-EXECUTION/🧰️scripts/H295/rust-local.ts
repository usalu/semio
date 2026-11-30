/** 🦀️ Lane H295: the land gate's own local Rust route for one crate whose `#[path]` test module a stage changes (the gate skips it): builds the scratch overlay of the stage, runs the crate's `cargo check --tests` there as one process, removes the overlay. Usage: `bun rust-local.ts <stage-dir> <crate>` with cwd = checkout, SEMIO_WORKSPACE_ROOT unset.
 * @see ./rust-check.ts */
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
const [stage,crate]=[resolve(process.argv[2]!),process.argv[3]!],root=process.cwd(),build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {landBuildOverlayV1,landRemoveOverlayV1}=await import(join(build,"🚉️land","🔬️gates","🟦️.ts"));
const {rustLocalV1}=await import(join(build,"🦀️rust-change","🚦️gate","🟦️.ts"));
const tree=join(stage,"tree"),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const walk=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?walk(join(directory,entry.name)):[join(directory,entry.name)]);
const bytes=new Map<string,Uint8Array>(),entries=walk(tree).map(file=>relative(tree,file)).map(path=>{const data=new Uint8Array(readFileSync(join(tree,path)));bytes.set(path,data);return {path,op:"write" as const,base:existsSync(join(root,path))?sha(readFileSync(join(root,path))):null,after:sha(data),area:"proof"};});
const changeset={stage:{version:1 as const,id:"proof",lane:"H295",title:"",bases:Object.fromEntries(entries.map(entry=>[entry.path,entry.base])),deletes:[]},entries,bytes};
const overlay=join(process.env.HOME!,".l","h295","agent");
const began=Date.now();
try{
 await landBuildOverlayV1(root,overlay,changeset);
 console.log("overlay built",(Date.now()-began)/1000,"s");
 const done=await rustLocalV1({overlay,group:{id:0,crates:[crate],jobs:1},phase:"check"});
 console.log(JSON.stringify({exitCode:done.exitCode,seconds:(Date.now()-began)/1000}));
 console.log(done.output.slice(-6000));
}finally{console.log("remove:",await landRemoveOverlayV1(overlay));}
process.exit(0);

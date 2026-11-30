/** H274 proof: the staged fleet type check against the LIVE fleet. The staged module (mirror copy) runs here and only ships: its fleet port is the real one of the land gate, wrapped so that the changeset it ships is the staged overlay of stage-typecheck (base = live digest, after = staged bytes). A worker type-checks the staged files in its overlay of its own replica; the printed result is read back by the staged parser. Nothing is type-checked here.
 * usage (cwd = checkout): bun real-typecheck.ts <mirror-dir> <stage-dir> */
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
const [mirror,stage]=[resolve(process.argv[2]!),resolve(process.argv[3]!)],root=process.cwd();
const {landRemoteFleetV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts"));
const tree=join(stage,"tree"),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const walk=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?walk(join(directory,entry.name)):[join(directory,entry.name)]);
const staged=walk(tree).map(file=>relative(tree,file)),bytes=new Map<string,Uint8Array>(),entries=staged.map(path=>{const data=new Uint8Array(readFileSync(join(tree,path)));bytes.set(path,data);const live=existsSync(join(root,path))?sha(readFileSync(join(root,path))):null;return {path,op:"write" as const,base:live,after:sha(data),area:"proof"};});
const checked=staged.filter(path=>path.endsWith(".ts")).sort();
const changeset={stage:{version:1 as const,id:"proof",lane:"H274",title:"",bases:Object.fromEntries(entries.map(entry=>[entry.path,entry.base])),deletes:[]},entries,bytes};
const real=landRemoteFleetV1(root,process.env);
const began=Date.now();
const outcome=await real({gate:{kind:"typecheck",paths:checked},changeset,language:"en",notice:(line:string)=>console.log("notice:",line)} as any);
console.log(JSON.stringify({kind:outcome.kind,worker:(outcome as any).worker,passed:(outcome as any).passed,reason:(outcome as any).reason,detail:(outcome as any).detail,lines:(outcome as any).lines?.slice(-25),seconds:(Date.now()-began)/1000}));
process.exit(0);

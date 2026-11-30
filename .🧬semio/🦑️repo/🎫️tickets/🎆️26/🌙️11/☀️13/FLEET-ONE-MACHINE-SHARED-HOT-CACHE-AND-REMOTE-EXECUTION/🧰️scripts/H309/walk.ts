// H309 debug: walks the import closure of one preparation program like captureProgram and reports every resolution the custody refuses. usage: SEMIO_WORKSPACE_ROOT=<overlay> bun walk.ts <overlay> <entry>
import {readFileSync} from "node:fs";
import {dirname,relative,sep,resolve,join} from "node:path";
const [root,entry]=[process.argv[2]!,process.argv[3]!];
const custody=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts"));
const sourceRoot=custody.cargoPreparationSourceRootV1();console.log(JSON.stringify({sourceRoot,state:process.env.SEMIO_MACHINE_STATE_DIRECTORY}));
const pending=new Set([entry]),seen=new Set<string>();let bad=0;
for(const path of pending){
 if(seen.has(path))continue;seen.add(path);
 try{custody.cargoPreparationProgramRootV1(root,sourceRoot,path);}catch(error){console.log("REFUSED source",path,(error as Error).message);bad++;continue;}
 if(!/\.[cm]?[jt]sx?$/.test(path))continue;
 const bytes=readFileSync(path);
 for(const edge of new Bun.Transpiler({loader:path.endsWith("tsx")?"tsx":path.endsWith("ts")?"ts":"js"}).scanImports(bytes.toString("utf8").replace(/^#![^\r\n]*/,""))){
  if(edge.kind!=="import-statement"&&edge.kind!=="require-call"||edge.path.startsWith("node:")||edge.path.startsWith("bun:"))continue;
  let selected:string;try{selected=Bun.resolveSync(edge.path,dirname(path));}catch(error){console.log("UNRESOLVED",path,edge.path);continue;}
  try{const r=custody.cargoPreparationProgramRootV1(root,sourceRoot,selected);if(!relative(r,selected).split(sep).includes("node_modules"))pending.add(selected);}catch(error){console.log("REFUSED",edge.path,"->",selected,"from",path);bad++;}
 }
}
console.log("done",seen.size,"bad",bad);

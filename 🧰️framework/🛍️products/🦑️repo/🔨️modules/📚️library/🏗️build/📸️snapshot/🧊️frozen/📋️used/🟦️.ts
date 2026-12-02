import {existsSync,statSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {resolveTypecheckPathsV1} from "../../../🔬️typecheck/🟦️.ts";
import {VERDICT_REUSE_FILE_SYSTEM_V1,verdictReuseKeyV1} from "../../../🔁️verdict-reuse/🟦️.ts";
import {landBareResolverV1} from "../../../🚉️land/🧭️resolver/🟦️.ts";

const slash=(path:string):string=>path.split(sep).join("/");

/** 📋️ The files a command is known to use before it runs, from its arguments alone: for `test-file` and `test` every selected test file with its resolved import closure, its member directory and declared fixtures (the inputs of the verdict reuse key); for `typecheck` the files it is asked to check. Paths are checkout-relative (`/`) and read from the snapshot. A command whose arguments name no file gives nothing here and is judged over the whole closure. */
export function snapshotUsedOfOperationV1(request:Readonly<{root:string;cwd:string;operation:readonly string[];arguments:readonly string[]}>):readonly string[]{
 const command=request.operation[0]??"",used=new Set<string>(),files:string[]=[];
 const named:string[]=[];
 for(const argument of request.arguments){
  if(argument.startsWith("-"))continue;
  const absolute=resolve(request.cwd,argument),inside=relative(request.root,absolute);
  if(inside===""||inside.startsWith("..")||isAbsolute(inside)||!existsSync(absolute))continue;
  named.push(absolute);
  if(statSync(absolute).isFile())files.push(absolute);
 }
 if(command==="test-file"||command==="test"){
  const ports={...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([request.root])};
  for(const file of files){
   used.add(slash(relative(request.root,file)));
   const key=verdictReuseKeyV1({file,root:request.root,ports});
   if(key.kind==="key")for(const entry of [...key.inputs.closure,...key.inputs.member,...key.inputs.fixtures])used.add(entry.path);
  }
 }
 if(command==="typecheck"&&named.length)try{for(const path of resolveTypecheckPathsV1(request.root,request.cwd,named).check)used.add(path);}catch{}
 return [...used].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
}

import {existsSync,statSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {resolveTypecheckPathsV1} from "../../../🔬️typecheck/🟦️.ts";
import {VERDICT_REUSE_FILE_SYSTEM_V1,VERDICT_REUSE_POLICY_V1,importClosureOfFileV1,memberDirectoryOfTestV1} from "../../../🔁️verdict-reuse/🟦️.ts";
import {landBareResolverV1} from "../../../🚉️land/🧭️resolver/🟦️.ts";

const slash=(path:string):string=>path.split(sep).join("/");

/** 📋️ The sources a command is known to use before it runs, from its arguments alone: for `test-file` and `test` every selected test file, its full resolved import closure (no bound: a reuse key may refuse a large closure, a snapshot must not) and its member directory, whose files include what a test reads at run time (oracles, fixtures, schemas); for `typecheck` the files it is asked to check. `files` are checkout-relative files, `directories` checkout-relative trees whose every file belongs to the scope.
 * @see ../../../🔁️verdict-reuse/🟦️.ts */
export function snapshotScopeOfOperationV1(request:Readonly<{root:string;cwd:string;operation:readonly string[];arguments:readonly string[]}>):Readonly<{files:readonly string[];directories:readonly string[]}>{
 const command=request.operation[0]??"",used=new Set<string>(),directories=new Set<string>(),files:string[]=[],named:string[]=[];
 for(const argument of request.arguments){
  if(argument.startsWith("-"))continue;
  const absolute=resolve(request.cwd,argument),inside=relative(request.root,absolute);
  if(inside===""||inside.startsWith("..")||isAbsolute(inside)||!existsSync(absolute))continue;
  named.push(absolute);
  if(statSync(absolute).isFile())files.push(absolute);
 }
 if(command==="test-file"||command==="test"){
  const ports={...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([request.root])},policy={...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:Number.MAX_SAFE_INTEGER};
  for(const file of files){
   used.add(slash(relative(request.root,file)));
   for(const path of importClosureOfFileV1(file,request.root,ports,policy).files)used.add(slash(relative(request.root,path)));
   const member=relative(request.root,memberDirectoryOfTestV1(file,policy));
   if(member!==""&&!member.startsWith("..")&&!isAbsolute(member))directories.add(slash(member));
  }
 }
 if(command==="typecheck"&&named.length)try{for(const path of resolveTypecheckPathsV1(request.root,request.cwd,named).check)used.add(path);}catch{}
 const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
 return {files:[...used].sort(order),directories:[...directories].sort(order)};
}

const treeFiles=(root:string,directory:string,found:Set<string>):void=>{
 for(const entry of VERDICT_REUSE_FILE_SYSTEM_V1.list(resolve(root,directory))??[]){
  if(entry.directory){if(!VERDICT_REUSE_POLICY_V1.skipFolders.includes(entry.name))treeFiles(root,directory+"/"+entry.name,found);}
  else found.add(directory+"/"+entry.name);
 }
};

/** 📋️ The files a command is known to use before it runs: the files and the files below the directories of its scope, sorted by bytes.
 * @see snapshotScopeOfOperationV1 */
export function snapshotUsedOfOperationV1(request:Readonly<{root:string;cwd:string;operation:readonly string[];arguments:readonly string[]}>):readonly string[]{
 const scope=snapshotScopeOfOperationV1(request),used=new Set(scope.files);
 for(const directory of scope.directories)treeFiles(request.root,directory,used);
 return [...used].sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right)));
}

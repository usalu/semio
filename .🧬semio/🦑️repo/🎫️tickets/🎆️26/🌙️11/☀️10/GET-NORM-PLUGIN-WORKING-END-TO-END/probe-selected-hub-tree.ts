import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const [root,scratch,cargoHome]=process.argv.slice(2);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const load=(path:string)=>import(pathToFileURL(join(process.cwd(),library,path)).href);
const {manifestClosureV1}=await load("⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts");
const {closedWorkspaceV1,lockWithinV1,materializeClosedWorkspaceV1}=await load("🏗️build/🦀️cargo-closure/🟦️.ts");
const {packageDirectoriesV1}=await load("🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts");
const workspace=join(root,"🌎️hub");
const names=["norm","norm-energy","norm-eurocode","norm-eurocode-materials","norm-eurocode-structural"].map(name=>"semio-hub-"+name+"-component");
const roots=packageDirectoriesV1(root,workspace,names);
if(!roots)throw Error("Selected Hub package directory missing");
const closure=manifestClosureV1(root,roots,{scope:"package",tests:"all"});
const closed=closedWorkspaceV1({root,workspace,closure});
const temporary=mkdtempSync(join(scratch,"private-tree-")),done=Symbol();
const environment={...process.env,CARGO_HOME:cargoHome,RUSTC:"rustc",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"",CARGO_NET_OFFLINE:"true"};
const run=(arguments_:string[],stdout:"ignore"|"inherit")=>{
 const result=spawnSync("cargo",arguments_,{cwd:process.cwd(),env:environment,stdio:["ignore",stdout,"pipe"],encoding:"utf8",timeout:120_000});
 if(result.status!==0)throw Error(result.stderr||String(result.error??result.status));
};
try{
 materializeClosedWorkspaceV1(closed,temporary,manifest=>{
  run(["metadata","--format-version=1","--offline","--manifest-path",manifest],"ignore");
  lockWithinV1(readFileSync(join(dirname(manifest),"Cargo.lock"),"utf8"),closed.lock);
  run(["tree","--locked","--offline","--manifest-path",manifest,"--target","wasm32-wasip2","--prefix","none","--format","{p} features={f}","-e","normal,build",...names.flatMap(name=>["-p",name])],"inherit");
  throw done;
 });
}catch(error){
 if(error!==done)throw error;
}finally{
 rmSync(temporary,{recursive:true,force:true});
}

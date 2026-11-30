// H304 acceptance: the H287 stages (bundle of stage-1..3) in a real land overlay built by the production worker overlay port, the staged Rust scope and plan, and the staged cargo gate worker running the real `repo cargo` per group inside the overlay. Prints one JSON line per group.
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawn} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import {createCheckoutTestsV1} from "../../proof/cg/👷️worker/🟦️.ts";
import {rustScopeOfV1} from "../../proof/rc/🚦️gate/🟦️.ts";
import {rustPlanV1} from "../../proof/rc/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const bundle=JSON.parse(readFileSync(join(import.meta.dir,"../../proof-h287/bundle.json"),"utf8")) as {files:Record<string,string>;deletes:string[]};
const only=process.env.H304_GROUPS;
const {landWorkerOverlayV1}=await import(join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/👷️remote-worker/🟦️.ts"));

test("H287 stages compile in a land overlay on this worker",async()=>{
 const bytesOf=new Map<string,Uint8Array>(),pathBytes=new Map<string,Uint8Array>();
 const entries=Object.entries(bundle.files).sort((a,b)=>a[0]<b[0]?-1:1).map(([path,text])=>{
  const data=new TextEncoder().encode(text),after=sha(data),live=join(checkout,path);bytesOf.set(after,data);pathBytes.set(path,data);
  return {path,op:"write" as const,...existsSync(live)?{base:sha(readFileSync(live))}:{},after};
 });
 const environment=Object.fromEntries(Object.entries(process.env).filter(([name,value])=>value!==undefined&&!["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_CAPABILITIES","SEMIO_SCRIPT_POLICY","SEMIO_PROCESS_OWNER_CONTEXT"].includes(name))) as Record<string,string>;
 const t0=Date.now(),built=await landWorkerOverlayV1(checkout,environment)({nonce:"b".repeat(32),entries,read:async after=>bytesOf.get(after)!});
 console.log(JSON.stringify({step:"overlay",seconds:(Date.now()-t0)/1000,directory:built.directory}));
 try{
  const seen=rustScopeOfV1({root:checkout,overlay:built.directory,entries:entries.map(row=>({path:row.path,op:row.op})),bytes:pathBytes});
  console.log(JSON.stringify({step:"scope",mode:seen.scope.mode,touched:seen.scope.touched.length,dependents:seen.scope.dependents.length,unverified:seen.scope.unverified,touchedNames:seen.scope.touched.slice(0,80)}));
  const groups=rustPlanV1(seen.graph,seen.scope,undefined),touchedGroups=groups.filter(group=>group.crates.every(crate=>seen.scope.touched.includes(crate)));
  console.log(JSON.stringify({step:"plan",groups:touchedGroups.map(group=>({crates:group.crates.length,workspace:group.workspace}))}));
  const worker=createCheckoutTestsV1({root:checkout,replica:{origin:"proof",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:file=>{try{return sha(readFileSync(join(checkout,file)));}catch{return undefined;}}},repo:process.env.SEMIO_REPO_BINARY??"repo",environment,waitMilliseconds:0,overlay:async()=>({directory:built.directory,dispose:()=>{}})});
  let failed=0;
  for(const [at,group] of touchedGroups.entries()){
   if(only!==undefined&&!only.split(",").includes(String(at)))continue;
   const manifests=group.crates.map(crate=>posix.join(seen.graph.directories.get(crate)!,"Cargo.toml"));
   const request=new TextEncoder().encode(JSON.stringify({version:1,nonce:sha(String(at)+Date.now()).slice(0,32),file:manifests[0],fileSha256:entries[0]!.after,cut:{},language:"en",budgetSeconds:3300,overlay:{entries,gate:{kind:"cargo",paths:manifests}}}));
   const begun=await worker.begin(request,new AbortController().signal,async path=>bytesOf.get(path.split("/").pop()!)!);
   if(begun.kind!=="run"){console.log(JSON.stringify({step:"group",at,begun:JSON.stringify(begun).slice(0,600)}));failed++;continue;}
   if(begun.answer!==undefined){console.log(JSON.stringify({step:"group",at,answered:new TextDecoder().decode(begun.answer.stdout).slice(0,600)}));failed++;continue;}
   const started=Date.now(),result=await new Promise<{code:number;out:Uint8Array;err:Uint8Array}>(finish=>{
    const child=spawn(begun.argv[0]!,begun.argv.slice(1),{cwd:begun.cwd,env:begun.env,stdio:["ignore","pipe","pipe"]}),out:Buffer[]=[],err:Buffer[]=[];
    child.stdout.on("data",chunk=>out.push(chunk));child.stderr.on("data",chunk=>err.push(chunk));
    child.on("close",code=>finish({code:code??-1,out:Buffer.concat(out),err:Buffer.concat(err)}));
   });
   const wrapped=await begun.finish({exitCode:result.code,stdout:result.out,stderr:result.err}),document=JSON.parse(new TextDecoder().decode(wrapped.stdout));
   if(result.code!==0)failed++;
   console.log(JSON.stringify({step:"group",at,crates:group.crates.length,workspace:group.workspace,argv:begun.argv.slice(1,14),exit:result.code,seconds:(Date.now()-started)/1000,errors:document.result.errors,built:document.result.built.length,tail:String(document.result.tail).slice(-1500),raw:Buffer.from(result.err).toString("utf8").slice(0,1500)}));
  }
  console.log(JSON.stringify({step:"verdict",failedGroups:failed}));
  expect(failed).toBe(0);
 }finally{built.dispose();}
},7200000);

/** 🧪️ Whether a recorded walk is judged unchanged although one of its modules got a new import: a module is read, replaced while the round runs and stored; a new process then judges the record of before. Made-up tree and machine state in the temporary folder; with live's module or, exchanged at load, a stage's. usage, from the checkout root: stale-plan-proof.ts <live|path of another script-inputs> */
import{mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/",[,,which,role,root,record]=process.argv;
if(which!=="live")Bun.plugin({name:"exchange",setup(build){build.onLoad({filter:/🧭️script-inputs\/🟨️\.mjs$/u},()=>({contents:readFileSync(which!,"utf8"),loader:"js"}));}});
const child=(state:string,...args:string[])=>{const run=Bun.spawnSync([process.execPath,import.meta.path,which!,...args],{env:{...process.env,SEMIO_MACHINE_STATE_DIRECTORY:state},stderr:"pipe"});if(run.exitCode!==0)throw Error(run.stderr.toString().slice(-800));return run.stdout.toString().trim().split("\n").at(-1)!;};
if(role===undefined){
 const tree=realpathSync(mkdtempSync(join(tmpdir(),"stale-plan-"))),state=realpathSync(mkdtempSync(join(tmpdir(),"stale-plan-state-")));
 try{
  for(const[name,text]of Object.entries({"entry.ts":'import "./old.ts";export {};\n',"old.ts":"export const old=1;\n","fresh.ts":"export const fresh=1;\n","package.json":'{"name":"stale-plan"}\n'}))writeFileSync(join(tree,name),text);
  await Bun.sleep(2500);
  const before=child(state,"walk",tree);console.log("recorded walk",JSON.parse(before).files);
  child(state,"race",tree);
  console.log("text now",JSON.stringify(readFileSync(join(tree,"entry.ts"),"utf8")));
  console.log("judged unchanged by a new process:",child(state,"judge",tree,before));
 }finally{rmSync(tree,{recursive:true,force:true});rmSync(state,{recursive:true,force:true});}
}else{
 const inference=await import(D+"🟨️.mjs") as any;await inference.libraryBootstrap;const scripts=await import(D+"🧭️script-inputs/🟨️.mjs") as any;
 const question={roots:[join(root!,"entry.ts")],requiredSources:false},cache=inference.createScriptInputCache({workspaceRoot:root});cache.generatedOutput=()=>undefined;
 const segments=scripts.closureGraphSegmentsV1(cache,root,question);
 if(role==="walk"){const fact=await scripts.closureGraphAnswerV1(cache,root,question,{});await scripts.flushClosureGraphsV1(undefined);console.log(JSON.stringify({segments,fact,files:cache.closureGraph.reach([...cache.closureGraph.records()].filter((r:any)=>r.name.endsWith("entry.ts")).map((r:any)=>r.key)).names}));}
 if(role==="race"){const pass={};writeFileSync(join(root!,"entry.ts"),'import "./old.ts";export {};\n\n');await Bun.sleep(2500);cache.closureGraph=undefined;await scripts.closureGraphPassV1(cache,root,[question],{pass,graph:(await import(D+"🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any).createClosureGraphV1()});writeFileSync(join(root!,"entry.ts"),'import "./old.ts";import "./fresh.ts";export {};\n');await Bun.sleep(2500);await scripts.closureGraphAnswerV1(cache,root,question,pass);await scripts.flushClosureGraphsV1(undefined);console.log("stored");}
 if(role==="judge"){const row=JSON.parse(record!);console.log(scripts.closureGraphFactHoldsV1(root,row.segments,row.fact));}
}
process.exit(0);

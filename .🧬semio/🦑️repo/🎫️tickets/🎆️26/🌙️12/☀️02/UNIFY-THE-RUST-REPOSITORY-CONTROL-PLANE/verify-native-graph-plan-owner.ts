import {strict as assert} from "node:assert";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),load=(path:string)=>import(pathToFileURL(resolve(root,path)).href);
const {reserveNativeSliceV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/native.ts");
const actor=resolve(process.argv[2]!),base=mkdtempSync(resolve(import.meta.dir,"🗑️generated","graph-plan-"));
const gate=join(base,"gate"),init=spawnSync(resolve(import.meta.dir,"🗑️generated","capacity-lock-actor"),["--init",gate],{encoding:"utf8"});
assert.equal(init.status,0,init.stderr);
const environment={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_HOST_CAPACITY_")&&!name.startsWith("SEMIO_AGENT_SESSION"))),SEMIO_TOOL_REPO:actor,SEMIO_HOST_CAPACITY_DIRECTORY:gate,SEMIO_AGENT_SESSION_DIRECTORY:join(base,"sessions")};
delete environment.SEMIO_HOST_CAPACITY_GRANT;
delete environment.SEMIO_HOST_CAPACITY_PLAN;
const wait=async(test:()=>boolean)=>{for(let n=0;n<200;n++){if(test())return;await Bun.sleep(50);}assert(test());};
const rows=(folder:string)=>readdirSync(join(gate,folder)).filter(name=>name.endsWith(".json"));
const owner=()=>{
 const [file]=rows("grants");
 return file?JSON.parse(readFileSync(join(gate,"grants",file),"utf8")):undefined;
};
const mode=process.argv[3]??"active",tiny=mode==="result-mini"||mode==="pool-mini";
const abort=new AbortController(),timeout=setTimeout(()=>abort.abort(Error("Graph worker proof deadline")),mode.startsWith("result")||tiny?240000:60000);
let externalWorkspace:string|undefined;
let reservation: Awaited<ReturnType<typeof reserveNativeSliceV1>>|undefined;
let worker:Awaited<ReturnType<NonNullable<typeof reservation>["launch"]>>|undefined;
const cancel=Error("Controlled graph worker cancellation");
try {
 if(mode==="queued"){
  const pending=reserveNativeSliceV1({megabytes:512,minimumMegabytes:384,floorMegabytes:256,signal:abort.signal},
   {...environment,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"2048",SEMIO_HOST_CAPACITY_CORES:"2"});
  void pending.catch(()=>undefined);
  await wait(()=>rows("queue").length===1);
  const queued=JSON.parse(readFileSync(join(gate,"queue",rows("queue")[0]!),"utf8"));
  assert.equal(queued.request.operation,"graph-plan");
  assert.equal(owner(),undefined);
  abort.abort(cancel);
  await assert.rejects(pending,error=>error===cancel);
  assert.equal(rows("queue").length,0);
  assert.equal(rows("grants").length,0);
  console.log(JSON.stringify({version:1,queuedCancelled:true,ledgerEmpty:true,queued}));
 }else{
  const booking=mode.startsWith("result")?1280:512;
  if(mode!=="pool-mini"){
   reservation=await reserveNativeSliceV1({megabytes:booking,minimumMegabytes:booking,signal:abort.signal},environment);
   assert(reservation);
   assert.equal(owner()?.operation,"graph-plan");
   assert.equal(owner()?.reservedMegabytes,reservation.megabytes);
  }
  if(mode==="invalid"){
   const unpaired=join(base,"unpaired");
   mkdirSync(unpaired);
   await assert.rejects(reservation.launch({root:unpaired,arguments:["show","projects"]},environment),/exited \(2\)/u);
   assert.equal(owner(),undefined);
   console.log(JSON.stringify({version:1,unpairedRefused:true,ledgerEmpty:true}));
  }else{
  const routing=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const other=mode==="foreign"||tiny;
  if(tiny){
   const parent=process.env.SEMIO_PRIVATE_REPOSITORY_PARENT;
   assert(parent,"A case-sensitive ticket fixture volume is required");
   externalWorkspace=mkdtempSync(join(parent,"gp-"));
  }
  const workspace=externalWorkspace??(other?join(base,"checkout"):root);
  const args=["show","project",other?"mini":"@semio-tech/repo-test-domain"];
  if(other){
   const project=join(workspace,"mini");
   mkdirSync(project,{recursive:true});
   const write=(file:string,row:unknown)=>writeFileSync(file,JSON.stringify(row)+"\n");
   write(join(workspace,"package.json"),{name:"native-graph-plan-fixture",private:true,workspaces:["mini"]});
   write(join(workspace,"📋️project.json"),{name:"native-graph-plan-fixture",root:"."});
   write(join(workspace,"📋️build-owners.json"),{version:1,owners:[{name:"mini",root:"mini",manifest:"mini/📋️project.json",packages:["mini"]}],catalogProviders:[]});
   write(join(project,"package.json"),{name:"mini",version:"1.0.0",type:"module",exports:"./index.ts"});
   write(join(project,"📋️project.json"),{name:"mini",root:"mini",namedInputs:{default:["{projectRoot}/index.ts"]},
    targets:{build:{executor:"repo:noop",inputs:["default"],outputs:[]}}});
   writeFileSync(join(project,"index.ts"),"export const value = 1;\n");
   if(tiny){
    const inputs=[
     "🧰️framework/🔨️modules/🖱️ui/🎚️axes/🔣️.json",
     "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json",
     "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json",
    ];
    for(const input of inputs){
     const destination=join(workspace,input);
     assert(destination.length<=256,"The fixture path must fit the repository limit");
     mkdirSync(resolve(destination,".."),{recursive:true});
     writeFileSync(destination,readFileSync(join(root,input)));
    }
   }
  }
  const {createBuildBootstrapCapabilitiesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts");
  const caps=await createBuildBootstrapCapabilitiesV1(workspace,args,environment);
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"fixture:resident-graph-plan",maximumElapsedMilliseconds:0},caps,Date.now()),async(original:unknown)=>{
   const workerEnvironment=tiny?{...environment,SEMIO_NATIVE_STORAGE_BACKEND:"directory-partition",SEMIO_FLEET_GRAPH:"off"}:environment;
   const routed=routing.scriptInvocationEnvironment(original,workerEnvironment);
   if(mode==="pool-mini"){
    const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/";
    const {createSlicePoolV1}=await load(path+"🟨️.mjs");
    Object.assign(process.env,routed);
    let funded=false,progress=0;
    const pool=createSlicePoolV1({
     workerUrl:pathToFileURL(resolve(root,path,"👷️worker.ts")),maximum:1,unlearnedMegabytes:1280,
     elasticity:{minimumMegabytes:512,maximumMegabytes:1280},
     reserve:async(ask:Parameters<typeof reserveNativeSliceV1>[0])=>{
      const booked=await reserveNativeSliceV1(ask,process.env);
      assert(booked);
      const grant=owner();
      assert.equal(grant?.operation,"graph-plan");
      assert.equal(grant?.reservedMegabytes,booked.megabytes);
      assert.equal(grant?.retainReservation,true);
      funded=true;
      return booked;
     },
    });
    try{
     const answer=await pool.run({root:workspace,arguments:args,tool:"semio",graphPolicy:"fresh"},
      {signal:abort.signal,onProgress:()=>{progress++;}});
     assert.deepEqual(Object.keys(answer.graph.projects),["mini"]);
     assert(answer.graph.projects.mini.targets.build);
     assert(funded&&progress>0);
     await wait(()=>rows("grants").length===0&&rows("queue").length===0);
     console.log(JSON.stringify({version:1,nativePool:true,projects:["mini"],progress,ledgerEmpty:true}));
    }finally{await pool.close();}
    return;
   }
   assert(reservation);
   worker=await reservation.launch({root:workspace,arguments:args,tool:"semio",graphPolicy:tiny?"fresh":"current",heartbeatMilliseconds:2000},routed);
   assert(owner()?.attachments?.some((entry:{pid:number})=>entry.pid===worker?.pid));
   console.log(JSON.stringify({version:1,worker:worker.pid,grant:owner(),workspace,started:true}));
   assert(worker.alive());
   const pid=worker.pid;
   if(mode==="foreign"&&(process.platform==="darwin"||process.platform==="linux")){
    const cwd=process.platform==="linux"?realpathSync("/proc/"+pid+"/cwd"):(()=>{
     const observed=spawnSync("/usr/sbin/lsof",["-a","-p",String(pid),"-d","cwd","-Fn"],{encoding:"utf8",timeout:5000});
     assert.equal(observed.status,0,observed.stderr);
     const path=observed.stdout.split("\n").find(line=>line.startsWith("n"))?.slice(1);
     assert(path);
     return realpathSync(path);
    })();
    assert.equal(cwd,realpathSync(workspace));
    console.log(JSON.stringify({version:1,physicalChildCwd:cwd}));
   }
   if(mode==="result"||mode==="result-mini"){
    let lastPhase:unknown;
    const result=await new Promise<Record<string,unknown>>((resolve,reject)=>{
     worker.on("message",(message:Record<string,unknown>)=>{
      if(message.type==="progress"&&message.phase!==lastPhase){lastPhase=message.phase;console.log(JSON.stringify({version:1,phase:lastPhase}));}
      if(message.type==="done")resolve(message);
      else if(message.type==="error")reject(Error(JSON.stringify(message)));
     });
     worker.on("exit",(code:number,signal:string)=>reject(Error("Slice exited "+code+"/"+signal+" "+worker.stderrTail())));
    });
    const graph=result.graph as {projects?:Record<string,{targets?:Record<string,unknown>}>}|undefined;
    assert(graph?.projects);
    if(tiny){
     assert.deepEqual(Object.keys(graph.projects),["mini"]);
     assert(graph.projects.mini?.targets?.build);
    }
    console.log(JSON.stringify({version:1,result:true,projects:Object.keys(graph.projects),generationPin:result.generationPin}));
   }
   abort.abort(cancel);
   await worker.terminate();
   await wait(()=>rows("grants").length===0&&rows("queue").length===0);
   assert.throws(()=>process.kill(pid,0),{code:"ESRCH"});
   console.log(JSON.stringify({version:1,activeCancelled:mode==="active"||mode==="foreign",reaped:true,ledgerEmpty:true}));
  });
  }
 }
}finally{
 clearTimeout(timeout);
 reservation?.release();
 await worker?.terminate();
 if(rows("grants").length===0&&rows("queue").length===0){
  if(externalWorkspace)rmSync(externalWorkspace,{recursive:true});
  rmSync(base,{recursive:true});
 }
}

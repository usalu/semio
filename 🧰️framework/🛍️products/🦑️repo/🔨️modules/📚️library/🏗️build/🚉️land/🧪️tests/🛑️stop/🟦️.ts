import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {renderLandGatesV1} from "../../⌨️command/🟦️.ts";
import {landCancelV1} from "../../✂️child/🟦️.ts";
import {landStepV1} from "../../🕸️round/🟦️.ts";
import {landTestFilesV1} from "../../🔬️gates/🟦️.ts";
import {landTextV1,type LandTextKeyV1} from "../../📖️texts/🟦️.ts";
import {rustGraphV1,rustGraphYieldingV1} from "../../../🦀️rust-change/🟦️.ts";
import {rustSpawnV1} from "../../../🦀️rust-change/🚦️gate/🟦️.ts";
import rustPolicy from "../../../🦀️rust-change/🔣️.json" with {type:"json"};
import {drainV1,drainYieldingV1} from "../../../⏯️steps/🟦️.ts";
import {typecheckImporterLevelStepsV1,typecheckImporterLevelsV1} from "../../../🔬️typecheck/🟦️.ts";
import {affectedGraphStepsV1,affectedGraphV1} from "../../../🔬️test-file/🎯️affected/🟦️.ts";
import {readTestFilePolicyV1} from "../../../🔬️test-file/🟦️.ts";

const BUILD=join(import.meta.dir,"../../..");
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const crates=(root:string,count:number)=>{put(root,"Cargo.toml","[workspace]\n");for(let index=0;index<count;index++){put(root,`🧰️framework/c${index}/Cargo.toml`,`[package]\nname="c${index}"\n[dependencies]\n${index?`c${index-1}={path="../c${index-1}"}`:""}\n`);put(root,`🧰️framework/c${index}/src/lib.rs`,"");}};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"land-stop-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};

test("the first signal says so at once and aborts, a second one ends the process, and one that does not end in time does too",async()=>{
 const listeners=new Map<string,()=>void>(),said:string[]=[],exits:number[]=[];
 const make=(graceMilliseconds:number)=>landCancelV1((key,values)=>{said.push(landTextV1("de",key,values));},{graceMilliseconds,exit:code=>{exits.push(code);},on:(signal,listener)=>{listeners.set(signal,listener);},off:signal=>{listeners.delete(signal);}});
 const first=make(60000);
 listeners.get("SIGINT")!();
 expect([first.signal.aborted,said.length,exits]).toEqual([true,1,[]]);
 expect(said[0]).toContain("60");
 listeners.get("SIGTERM")!();
 expect(exits).toEqual([130]);
 first.close();expect(listeners.size).toBe(0);
 const late=make(20);
 listeners.get("SIGTERM")!();
 await new Promise(done=>setTimeout(done,60));
 expect(exits).toEqual([130,130]);
 late.close();
});

test("the graph read in steps equals the graph read at once, lets timers run and ends when cancelled",scratch(async directory=>{
 crates(directory,60);
 let turns=0;const timer=setInterval(()=>turns++,1);
 const slow=()=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,5);};
 try{
  const stepped=await rustGraphYieldingV1(directory,{tick:slow});
  expect([...stepped.dependencies]).toEqual([...rustGraphV1(directory).dependencies]);
  expect([...stepped.owners]).toEqual([...rustGraphV1(directory).owners]);
  expect(turns).toBeGreaterThan(1);
  const stop=new AbortController();setTimeout(()=>stop.abort(),60);
  const begin=Date.now();
  await expect(rustGraphYieldingV1(directory,{tick:()=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,50);},signal:stop.signal})).rejects.toBeDefined();
  expect(Date.now()-begin).toBeLessThan(1000);
 }finally{clearInterval(timer);}
}),30000);

test.if(process.platform!=="win32")("a cargo that ignores the request to stop is killed after the grace and leaves no process",scratch(async directory=>{
 const fake=join(import.meta.dir,"👶️cargo.sh"),mark=join(directory,"pid");chmodSync(fake,0o755);
 const stop=new AbortController(),held=process.env[rustPolicy.gate.binaryVariable];
 process.env[rustPolicy.gate.binaryVariable]=fake;
 const run=rustSpawnV1({root:directory,overlay:directory,group:{id:0,crates:["c0"],jobs:1,workspace:"Cargo.toml"},phase:"check",environment:{FAKE_PID:mark},signal:stop.signal,door:{kind:"overlay",root:directory,cwd:directory}} as never);
 const deadline=Date.now()+10000;
 while(!existsSync(mark)||!readFileSync(mark,"utf8").trim()){if(Date.now()>deadline)throw Error("the fake cargo did not start");await new Promise(done=>setTimeout(done,10));}
 const pid=Number(readFileSync(mark,"utf8")),begin=Date.now();
 stop.abort();
 await expect(run).rejects.toMatchObject({name:"AbortError"});
 expect(Date.now()-begin).toBeLessThan(5000);
 await new Promise(done=>setTimeout(done,100));
 expect(alive(pid)).toBe(false);
 if(held===undefined)delete process.env[rustPolicy.gate.binaryVariable];else process.env[rustPolicy.gate.binaryVariable]=held;
}),30000);

test.if(process.platform!=="win32")("a signal during a long graph read ends the process within 5 s",scratch(async directory=>{
 crates(directory,300);
 const child=spawn(process.execPath,[join(import.meta.dir,"👶️graph.ts"),"yielding",directory,BUILD],{stdio:["ignore","pipe","inherit"]});
 let out="",begin=0;
 child.stdout.on("data",chunk=>{out+=chunk;if(!begin&&out.includes("ready")){setTimeout(()=>{begin=Date.now();child.kill("SIGINT");},200);}});
 const code=await new Promise<number|null>(done=>child.on("close",done));
 expect([code,out.includes("cancelling"),out.includes("finished")]).toEqual([130,true,false]);
 expect(Date.now()-begin).toBeLessThan(5000);
}),30000);

test("a step before the gates says when it starts, at least every ten seconds while it runs, and how much it did in how long",async()=>{
 const lines:string[]=[];let at=0;
 const value=await landStepV1({language:"en",notice:line=>{lines.push(line);}},"step.graph",async tick=>{for(const done of [1,2,3]){at+=6000;tick(done);}return [1,2,3];},found=>found.length,()=>at);
 expect(value).toEqual([1,2,3]);
 expect(lines).toEqual(["Rust crate graph: started","Rust crate graph: running, 2 so far, 12 s","Rust crate graph: done, 3 in 18 s"]);
});

test("a gate row names the importers the type check did not judge",()=>{
 const lines=renderLandGatesV1({gates:[{id:"typecheck",status:"passed",seconds:1,detail:[],unjudged:["lib/far/a.ts","lib/far/b.ts"]}]} as never,"de");
 expect(lines.some(line=>line.includes("2 weitere")&&line.includes("lib/far/b.ts"))).toBe(true);
});

for(const [phase,trigger] of [["rust",["--file","cargo.pid"]],["silent",["--line","Rust crate graph: started"]]] as const)test.if(process.platform!=="win32")(`one SIGINT ends a landing ${phase==="rust"?"in its Rust gate":"in the silent phase before the first gate"} within 5 s, with no process or lock left and an honest overlay record`,scratch(async directory=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️stop-proof.py"),"--overlays",join(directory,"cache/overlay"),"--locks",join(directory,"live/locks"),trigger[0],trigger[0]==="--file"?join(directory,trigger[1]):trigger[1],"--",process.execPath,join(import.meta.dir,"👶️land.ts"),directory,phase],{encoding:"utf8",timeout:120000});
 expect(run.status,run.stdout+run.stderr).toBe(0);
}),150000);

for(const phase of ["tests","stage"] as const)test.if(process.platform!=="win32")(`one SIGINT ends ${phase==="tests"?"a landing in its tests gate":"repo stage test"} within 5 s although the test holds a child that ignores SIGTERM, and leaves a daemon that left the run and the shared service running`,scratch(async directory=>{
 const pids=["child.pid"].map(name=>join(directory,name)),service=join(directory,"service.pid"),daemon=join(directory,"daemon.pid");
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️stop-proof.py"),"--overlays",join(directory,"cache/overlay"),"--locks",join(directory,"live/locks"),"--file",service,"--spared",service,"--spared",daemon,"--after","1",...pids.flatMap(file=>["--pids",file]),...phase==="stage"?["--no-record"]:[],"--",process.execPath,join(import.meta.dir,"👶️land.ts"),directory,phase],{encoding:"utf8",timeout:140000});
 expect(run.status,run.stdout+run.stderr).toBe(0);
}),170000);

test("cancelling the tests gate signals nothing outside the run's own tree: a detached process the run started stays, whatever environment it carries",scratch(async directory=>{
 const stop=new AbortController();let daemon=0;
 try{
  await landTestFilesV1({overlay:directory,files:["x/🧪️tests/🟦️.ts"],language:"en",signal:stop.signal,notice:()=>{}},{run:async()=>{
   const child=spawn(process.execPath,["-e","setInterval(()=>{},1000);setTimeout(()=>process.exit(),30000);"],{detached:true,stdio:"ignore",env:process.env});
   daemon=child.pid!;child.unref();
   await new Promise(done=>setTimeout(done,300));
   stop.abort();
   return await new Promise<number>(()=>{});
  }});
  await new Promise(done=>setTimeout(done,500));
  expect(alive(daemon)).toBe(true);
 }finally{if(daemon&&alive(daemon))process.kill(daemon,"SIGKILL");}
}),30000);

const LEVELS_ORACLE=`import json,os,re,sys
root,target=sys.argv[1],sys.argv[2]
uses={}
for folder,_,names in os.walk(root):
    for name in names:
        if name.endswith(".ts"):
            path=os.path.relpath(os.path.join(folder,name),root).replace(os.sep,"/")
            with open(os.path.join(folder,name),encoding="utf-8") as handle:
                uses[path]={os.path.normpath(os.path.join(os.path.dirname(path),m)).replace(os.sep,"/") for m in re.findall(r'from "(\\.[^"]+)"',handle.read())}
levels,wanted,seen=[],{target},{target}
while wanted:
    found=sorted(p for p,u in uses.items() if p not in seen and u&wanted)
    if found: levels.append(found)
    wanted=set(found);seen|=wanted
print(json.dumps(levels))`;

test("the importer index and the affected walk give the same result in steps and end when cancelled between two of them",scratch(async directory=>{
 const root=join(directory,"tree"),folder=join(root,"🧰️framework/🔨️modules/🏃️process/x");mkdirSync(folder,{recursive:true});
 for(let index=0;index<300;index++)writeFileSync(join(folder,`m${index}.ts`),index?`export * from "./m${index>200?index-200:index-1}.ts";\n`:"export const zero=0;\n");
 const target="🧰️framework/🔨️modules/🏃️process/x/m0.ts",levels=typecheckImporterLevelsV1(root,[target],join(directory,"sync"));
 const oracle=spawnSync("python3",["-I","-c",LEVELS_ORACLE,root,target],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(levels.map(level=>[...level])).toEqual(JSON.parse(oracle.stdout));
 expect(await drainYieldingV1(typecheckImporterLevelStepsV1(root,[target],join(directory,"steps")),undefined,0)).toEqual(levels);
 const rules={...readTestFilePolicyV1().affected,scanRoots:["🧰️framework"]},walked=affectedGraphV1(root,rules,[".ts"],join(directory,"affected"));
 expect([...(await drainYieldingV1(affectedGraphStepsV1(root,rules,[".ts"],join(directory,"affected-steps")),undefined,0)).importers]).toEqual([...walked.importers]);
 for(const steps of [typecheckImporterLevelStepsV1(root,[target],join(directory,"a")),affectedGraphStepsV1(root,rules,[".ts"],join(directory,"b"))]){
  const cancel=new AbortController();setTimeout(()=>cancel.abort(),0);
  let taken=0;
  const counted=(function*(){for(;;){const step=steps.next();if(step.done)return step.value;taken++;yield;}})();
  await expect(drainYieldingV1(counted,cancel.signal,0)).rejects.toThrow();
  expect(taken).toBeLessThan(20);
 }
 expect(drainV1((function*(){yield;return 7;})())).toBe(7);
}),60000);

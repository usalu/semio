/** 🧪️ The fleet port of the gate: the requests it builds and how it reads recorded answers. No worker is asked and nothing is compiled.
 * @see ../🛰️fleet/🟦️.ts */
import {describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {GATE_POLICY_V1} from "../🟦️.ts";
import {compileStateV1} from "../🚪️release/🟦️.ts";
import {gateFleetPortsV1,gateOverlayV1,gateRequestV1,gateResultV1} from "../🛰️fleet/🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),bytes=(text:string)=>new TextEncoder().encode(text);
const files:Record<string,string>={"m/a.ts":"new","m/n.ts":"added","n/user.ts":"same"};
const read=(path:string)=>files[path]===undefined?null:bytes(files[path]!);
const published=(path:string)=>({"m/a.ts":sha("old"),"m/gone.ts":sha("gone"),"n/user.ts":sha("same")} as Record<string,string>)[path]??null;
const tsc={id:"typecheck",kind:"typecheck",paths:["m/a.ts","m/n.ts","n/user.ts"],scope:[]} as const;
const cargo={id:"cargo:w/Cargo.toml",kind:"cargo",paths:["w/c/Cargo.toml"],scope:["w/c"]} as const;
const tail=(rows:string[])=>[...rows].join("\n")+"\n";

describe("requests",()=>{
 test("the overlay carries the author's bytes against the published version",()=>{
  const overlay=gateOverlayV1(["m/a.ts","m/n.ts","m/gone.ts"],read,published);
  expect(overlay.entries).toEqual([{path:"m/a.ts",op:"write",base:sha("old"),after:sha("new")},{path:"m/gone.ts",op:"delete",base:sha("gone")},{path:"m/n.ts",op:"write",after:sha("added")}]);
  expect([...overlay.bytes.keys()].sort()).toEqual([sha("added"),sha("new")].sort());
 });
 test("a request is one checkout gate on an idle worker and never queued",()=>{
  const request=gateRequestV1(tsc,gateOverlayV1(["m/a.ts"],read,published),{root:"/r",environment:{}});
  expect(request).toMatchObject({root:"/r",file:"m/a.ts",budgetSeconds:600,language:"en",retryMilliseconds:0,environment:{SEMIO_WORKSPACE_ROOT:"/r"}});
  expect(request.overlay!.value.gate).toEqual({kind:"typecheck",paths:[...tsc.paths]});
 });
});

const block=(name:string,needs:string)=>`[[package]]\nname = "${name}"\nversion = "0.1.0"\n${needs}\n`;
const rust:Record<string,string>={"Cargo.toml":"[workspace]\nmembers=[\"c\",\"d\"]\n","c/Cargo.toml":"[package]\nname=\"c\"\n","c/src/lib.rs":"pub fn c(){}\n","d/Cargo.toml":"[package]\nname=\"d\"\n[dependencies]\nc={path=\"../c\"}\n","d/src/lib.rs":"","Cargo.lock":"version = 4\n\n"+block("c","")+block("d",'dependencies = [\n "c",\n]\n')};
const carriedPorts=(files:Record<string,string>,earlier:Record<string,string>,asked:unknown[],log="",exitCode=0)=>gateFleetPortsV1({root:"/r",environment:{},members:Object.keys(earlier),published:()=>null,previous:path=>earlier[path],origin:()=>"hub",read:path=>files[path]===undefined?null:bytes(files[path]!),
 tree:over=>{const held=(path:string)=>over.has(path)?over.get(path)??undefined:files[path];return{text:held,manifests:()=>Object.keys(files).filter(path=>path.endsWith("Cargo.toml")),entries:()=>[]};},
 lay:async()=>{},carried:async ask=>{asked.push([ask.workspace,ask.packages,ask.libraries]);return{kind:"ran",worker:"w1",exitCode,log,seconds:2};}});

describe("cargo goes by carried source",()=>{
 const check={id:"cargo:Cargo.toml",kind:"cargo",paths:["c/Cargo.toml","d/Cargo.toml"],scope:["c","d"]} as const,signal=new AbortController().signal;
 const run=async(files:Record<string,string>,earlier:Record<string,string>,log="",exitCode=0)=>{const asked:unknown[]=[],ports=carriedPorts(files,earlier,asked,log,exitCode);await ports.plan({typescript:[],importersOf:[],rust:Object.keys(earlier)},signal);return{answer:await ports.run(check,signal),asked};};
 test("a broken crate is red with file, line and code, and its dependent is blocked",async()=>{
  const{answer,asked}=await run(rust,{"c/src/lib.rs":""},"error[E0308]: mismatched types\n --> c/src/lib.rs:1:1\n\nerror: could not compile `c` (lib)\n",101);
  expect(asked).toEqual([["",["c","d"],true]]);
  expect(answer).toEqual({kind:"done",errors:[{path:"c/src/lib.rs",reason:"E0308: line 1: mismatched types"}],blocked:["d"]});
 });
 test("a manifest changed without its lock is red before any worker is asked",async()=>{
  const{answer,asked}=await run({...rust,"c/Cargo.toml":"[package]\nname=\"c\"\n[dependencies]\nd={path=\"../d\"}\n"},{"c/Cargo.toml":rust["c/Cargo.toml"]!});
  expect(asked).toEqual([]);
  expect(answer).toEqual({kind:"done",blocked:[],errors:[{path:"c/Cargo.toml",reason:'lock: Cargo.lock of workspace . lacks "d" in the dependencies of c, declared by c/Cargo.toml'}]});
 });
 test("a set that adds a line to an already unfit lock is not called broken",async()=>{
  const{answer}=await run({...rust,"c/Cargo.toml":"[package]\nname=\"c\"\n[dependencies]\nd={path=\"../d\"}\n","Cargo.lock":"version = 4\n\n"+block("c","")+block("d","")},{"c/Cargo.toml":rust["c/Cargo.toml"]!});
  expect(answer).toMatchObject({kind:"held",reason:"lockUnfit"});
 });
 test("Cargo's own refusal of the lock is named as the lock, not as the code",async()=>{
  const{answer}=await run(rust,{"c/src/lib.rs":""},"error: the lock file /w/Cargo.lock needs to be updated but --locked was passed to prevent this\n",101);
  expect(answer).toMatchObject({kind:"held",reason:"lockUnfit",problems:[{path:"Cargo.lock"}]});
  expect(compileStateV1({kind:"red",reason:"lockUnfit",problems:[{path:"Cargo.lock",reason:"r"}]}).problems).toEqual([{path:"Cargo.lock",reason:"lock:r"}]);
 });
 test("a lock that was already unfit holds the set without blaming it",async()=>{
  const{answer,asked}=await run({...rust,"Cargo.lock":"version = 4\n\n"+block("c","")+block("d","")},{"c/src/lib.rs":""});
  expect(asked).toEqual([]);
  expect(answer).toEqual({kind:"held",reason:"lockUnfit",problems:[{path:"Cargo.lock",reason:'live\'s lock of workspace . does not fit: it lacks "c" in the dependencies of d, declared by d/Cargo.toml'}]});
 });
});

describe("answers",()=>{
 const done=(result:unknown,origin="w1",exitCode=1)=>({kind:"done",origin,result,exitCode,stderr:"",streamed:false,seconds:3}) as const;
 test("a recorded type check reads into problems",()=>{
  const recorded=tail(["m/a.ts(3,7): error TS2322: Type 'string' is not assignable to type 'number'.","typecheck: FAILED, 1 errors, 0 declaration drifts, 3 files (1 importers), 46 errors elsewhere not counted, 45.5 s"]);
  const read=gateResultV1(tsc,done({kind:"typecheck",exitCode:1,tail:recorded}),"hub",GATE_POLICY_V1);
  expect(read).toEqual({kind:"done",errors:[{path:"m/a.ts",reason:"TS2322: Type 'string' is not assignable to type 'number'."}],blocked:[]});
 });
 test("a passed type check has no problems",()=>{
  expect(gateResultV1(tsc,done({kind:"typecheck",exitCode:0,tail:tail(["typecheck: passed, 3 files (1 importers), 46 errors elsewhere not counted, 45.5 s"])},"w1",0),"hub",GATE_POLICY_V1)).toEqual({kind:"done",errors:[],blocked:[]});
 });
 test("rows cut off, no totals and a failed exit without errors are no verdict",()=>{
  for(const recorded of [tail(["typecheck: FAILED, 2 errors, 0 declaration drifts, 3 files (1 importers), 0 errors elsewhere not counted, 4 s"]),"garbage"])
   expect(gateResultV1(tsc,done({kind:"typecheck",exitCode:1,tail:recorded}),"hub",GATE_POLICY_V1)).toMatchObject({kind:"none",cause:"refused"});
  expect(gateResultV1(cargo,done({kind:"cargo",exitCode:101,errors:{},built:[],tail:"error: no matching package"}),"hub",GATE_POLICY_V1)).toMatchObject({kind:"none",cause:"refused"});
 });
 test("a recorded cargo answer names errors below the repository and the crates it never compiled",()=>{
  const names=new Map([["w/c","c"],["w/d","d"]]);
  const read=gateResultV1({...cargo,paths:["w/c/Cargo.toml","w/d/Cargo.toml"],scope:["w/c","w/d"]},done({kind:"cargo",exitCode:101,errors:{base:{code:"E0425",message:"no value",file:"base/src/lib.rs",line:4}},built:[],tail:""}),"hub",GATE_POLICY_V1,{workspace:"w/Cargo.toml",names});
  expect(read).toEqual({kind:"done",errors:[{path:"w/base/src/lib.rs",reason:"E0425: line 4: no value"}],blocked:["w/c","w/d"]});
 });
 test("an answer of this machine does not count unless the policy says so",()=>{
  const answer=done({kind:"typecheck",exitCode:0,tail:"typecheck: passed, 1 files (0 importers), 0 errors elsewhere not counted, 1 s"},"hub",0);
  expect(gateResultV1(tsc,answer,"hub",GATE_POLICY_V1)).toMatchObject({kind:"none",cause:"refused"});
  expect(gateResultV1(tsc,answer,"hub",{...GATE_POLICY_V1,runHere:true}).kind).toBe("done");
 });
 test.each([["no-idle-machine","no-worker"],["queue-timeout","no-worker"],["no-compatible-worker","no-worker"],["worker-policy","refused"],["inputs-too-large","refused"],["infrastructure","worker-lost"],["deadline","worker-lost"],["silent","worker-lost"],["remote-failed-local-redo","worker-lost"]])("%s is %s and nothing runs here",(reason,cause)=>{
  expect(gateResultV1(tsc,{kind:"local",reason:reason as never,detail:"d",submitted:false},"hub",GATE_POLICY_V1)).toEqual({kind:"none",cause:cause as never,reason:reason+": d"});
 });
 test("the port asks the fleet once per check and hands back what it read",async()=>{
  const asked:unknown[]=[];
  const ports=gateFleetPortsV1({root:"/r",environment:{},members:["m/a.ts"],published,read,origin:()=>"hub",offload:async request=>{asked.push(request.overlay!.value);return {kind:"local",reason:"no-idle-machine",detail:"",submitted:false};}});
  expect(await ports.run(tsc,new AbortController().signal)).toEqual({kind:"none",cause:"no-worker",reason:"no-idle-machine: "});
  expect(asked).toEqual([{entries:[{path:"m/a.ts",op:"write",base:sha("old"),after:sha("new")}],gate:{kind:"typecheck",paths:[...tsc.paths]}}]);
 });
 test("the baseline runs the failing files without the members and names the clean ones",async()=>{
  const asked:unknown[]=[];
  const ports=gateFleetPortsV1({root:"/r",environment:{},members:["m/a.ts"],published,read,origin:()=>"hub",offload:async request=>{asked.push(request.overlay!.value);return done({kind:"typecheck",exitCode:0,tail:"typecheck: passed, 1 files (0 importers), 0 errors elsewhere not counted, 1 s"},"w1",0);}});
  expect(await ports.greenBefore(tsc,["n/user.ts"],new AbortController().signal)).toEqual({kind:"done",green:["n/user.ts"]});
  expect(asked).toEqual([{entries:[{path:"n/user.ts",op:"write",base:sha("same"),after:sha("same")}],gate:{kind:"typecheck",paths:["n/user.ts"]}}]);
 });
});


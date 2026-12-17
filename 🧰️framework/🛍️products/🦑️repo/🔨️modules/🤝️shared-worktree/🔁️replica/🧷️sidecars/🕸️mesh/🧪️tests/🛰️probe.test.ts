import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🛰️probe.json";
import {meshGateV1,meshGateVerdictV1,meshPolicyV1,meshProbeDueV1,meshProbeReasonV1,meshProbeRoundV1,meshPublishedAddressesV1,meshSchemaV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const python=(program:string,input:unknown)=>{const run=spawnSync("python3",["-I","-c",program],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout);};

test("ping identifies the answering origin separately from its authenticated caller",async()=>{
 const oracle=python('import json,sys\nprint(json.dumps([row["origin"] or None for row in json.load(sys.stdin)]))',fixture.pingIdentity);
 expect(oracle).toEqual(fixture.pingIdentity.map(row=>row.expected));
 const schema=compileJsonSchemaSubset({$ref:"#/definitions/GatePing"},meshSchemaV1);
 for(const row of fixture.pingIdentity){
  const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"mesh-ping-"));
  try{
   if(row.origin!==null)writeFileSync(join(directory,"origin.json"),JSON.stringify({originId:row.origin}));
   const ping=await meshGateV1(row.caller,"ping",directory);
   expect(ping.status).toBe(0);
   expect(schema.validate(ping.answer.result)).toEqual([]);
   expect(ping.answer.result.originId).toBe(row.expected);
   expect(ping.answer.notice.params.caller).toBe(row.caller);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("the login probe names why a peer cannot be logged in to, with an independent oracle",()=>{
 const oracle=python(`import json,re,sys\nr=json.load(sys.stdin)\ndef f(x):\n if x["answer"] is not None: return [True,"login"]\n e=x["error"]\n if x["status"]==127 or "ssh missing" in e: return [False,"no-ssh"]\n for pattern,name in [("Connection refused","refused"),("No route to host|Network is unreachable|Host is down","no-route"),("Permission denied","denied"),("Host key verification failed|REMOTE HOST IDENTIFICATION","host-key"),("no address","no-address"),("timed out|timeout","timeout")]:\n  if re.search(pattern,e,re.I): return [False,name]\n if e=="": return [False,"timeout"]\n return [False,"error"]\nprint(json.dumps([f(x) for x in r]))`,fixture.reason);
 expect(oracle).toEqual(fixture.reason.map(row=>[row.ok,row.expected]));
 expect(fixture.reason.map(row=>{const verdict=meshProbeReasonV1({status:row.status,answer:row.answer??undefined,error:row.error});return[verdict.ok,verdict.reason];})).toEqual(fixture.reason.map(row=>[row.ok,row.expected]));
});

test("a machine publishes the addresses of its real adapters, not those of virtual switches, and never nothing",()=>{
 const oracle=python(`import json,sys\nr=json.load(sys.stdin)\nnames=r["names"];macs=r["macs"]\nimport re\ndef virtual(name,rows):\n if any(re.search(p,name,re.I) for p in names): return True\n return any(row["mac"].lower().startswith(tuple(macs)) for row in rows)\nout=[]\nfor case in r["cases"]:\n kept=[];every=[]\n for name,rows in case["interfaces"].items():\n  for row in rows:\n   if row["family"]!="IPv4" or row["internal"] or row["address"].startswith("169.254."): continue\n   every.append(row["address"])\n   if not virtual(name,rows): kept.append(row["address"])\n out.append(kept if kept else every)\nprint(json.dumps(out))`,{names:meshPolicyV1.virtualInterfaces.names,macs:meshPolicyV1.virtualInterfaces.macPrefixes,cases:fixture.addresses});
 expect(oracle).toEqual(fixture.addresses.map(row=>row.expected));
 expect(fixture.addresses.map(row=>meshPublishedAddressesV1(row.interfaces as never))).toEqual(fixture.addresses.map(row=>row.expected));
});

test("the probe is spread over time: at most a batch per round, peers never probed first, then the oldest",()=>{
 const oracle=python(`import json,sys\nr=json.load(sys.stdin)\nout=[]\nfor c in r:\n peers=[p for p in c["roster"] if p!=c["self"]]\n due=[p for p in peers if p not in c["probes"] or c["nowMs"]-c["probes"][p]>=c["everyMs"]]\n due.sort(key=lambda p:(c["probes"].get(p,-1),p))\n out.append(due[:c["batch"]])\nprint(json.dumps(out))`,fixture.due);
 expect(oracle).toEqual(fixture.due.map(row=>row.expected));
 expect(fixture.due.map(row=>meshProbeDueV1({self:row.self,roster:row.roster.map(originId=>({originId})),probes:Object.fromEntries(Object.entries(row.probes).map(([peer,atMs])=>[peer,{atMs,ok:true,reason:"login"}])),nowMs:row.nowMs,everyMs:row.everyMs,batch:row.batch}))).toEqual(fixture.due.map(row=>row.expected));
});

test("the gate answers the ping verb without a census and a probe round records time and reason per peer, bounded and cancellable",async()=>{
 expect(meshGateVerdictV1("ping")).toEqual({ok:true,verb:"ping",args:[]});
 expect(meshGateVerdictV1("ping now").ok).toBe(false);
 const roster=["g1-a","g1-b","g1-c","g1-d","g1-e"].map(originId=>({originId,port:22977,user:"u",addresses:["10.0.0.1"]}));
 const calls:string[]=[];
 const outcomes:Record<string,{status:number;answer?:unknown;error:string}>={"g1-b":{status:0,answer:{ok:true},error:""},"g1-c":{status:255,error:"ssh: connect to host 10.0.0.1 port 22977: Connection refused"},"g1-d":{status:255,error:"Permission denied (publickey)."}};
 const call=async(input:{peer:{originId:string};verb:string})=>{calls.push(input.peer.originId+":"+input.verb);return outcomes[input.peer.originId]??{status:255,error:""};};
 const first=await meshProbeRoundV1({self:"g1-a",roster,probes:{},nowMs:5_000_000,call,directory:"/nowhere"});
 expect(calls).toEqual(["g1-b:ping","g1-c:ping"]);
 expect(first).toEqual({"g1-b":{atMs:5_000_000,ok:true,reason:"login",failures:0,nextMs:5_900_000},"g1-c":{atMs:5_000_000,ok:false,reason:"refused",error:"ssh: connect to host 10.0.0.1 port 22977: Connection refused",failures:1,nextMs:5_030_000}});
 const second=await meshProbeRoundV1({self:"g1-a",roster,probes:first,nowMs:5_060_000,call,directory:"/nowhere"});
 expect(Object.keys(second).sort()).toEqual(["g1-b","g1-c","g1-d","g1-e"]);
 expect(calls.slice(2)).toEqual(["g1-d:ping","g1-e:ping"]);expect(second["g1-b"]).toEqual(first["g1-b"]);expect(second["g1-c"]).toEqual(first["g1-c"]);
 const third=await meshProbeRoundV1({self:"g1-a",roster,probes:second,nowMs:5_061_000,call,directory:"/nowhere"});
 expect(calls.slice(4)).toEqual(["g1-c:ping"]);expect(third["g1-c"]).toMatchObject({failures:2,nextMs:5_121_000});expect(third["g1-b"]).toEqual(first["g1-b"]);
 expect(second["g1-d"]).toMatchObject({ok:false,reason:"denied"});expect(second["g1-e"]).toMatchObject({ok:false,reason:"timeout"});
 const gone=await meshProbeRoundV1({self:"g1-a",roster:roster.slice(0,2),probes:second,nowMs:5_120_000,call,directory:"/nowhere"});
 expect(Object.keys(gone)).toEqual(["g1-b"]);
 const abort=new AbortController();let count=0;
 const slow=async()=>{count++;abort.abort();return{status:0,answer:{ok:true},error:""};};
 const stopped=await meshProbeRoundV1({self:"g1-a",roster,probes:{},nowMs:6_000_000,call:slow,directory:"/nowhere",signal:abort.signal});
 expect(count).toBe(1);expect(Object.keys(stopped)).toEqual(["g1-b"]);
 const state={version:1,originId:"g1-a",wallMs:1,service:"running",accepted:1,known:1,sshd:{pid:null,ageMs:null,logTail:"",serviceTail:""},peers:{},notice:null,probes:second};
 expect(compileJsonSchemaSubset({$ref:"#/definitions/MeshState"},meshSchemaV1).validate(state).length).toBe(0);
 const bad={...state,probes:{"g1-b":{atMs:1,ok:false,reason:"invented"}}};
 expect(compileJsonSchemaSubset({$ref:"#/definitions/MeshState"},meshSchemaV1).validate(bad).length).toBeGreaterThan(0);
});

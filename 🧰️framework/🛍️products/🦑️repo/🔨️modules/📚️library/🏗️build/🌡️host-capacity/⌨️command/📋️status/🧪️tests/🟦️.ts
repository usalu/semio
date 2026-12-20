import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {runCapacityCommandV1} from "../../🟦️.ts";
import {agentSessionAddressV1,agentSessionStoreV1,deriveAgentSessionV1,openAgentSessionV1} from "../../../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import fixture from "./report.json" with {type:"json"};
import chargeFixture from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️charge-report/🔣️.json" with {type:"json"};
import diskSchema from "../../../🧹️disk-watermark/🧬️schema/🔣️.json" with {type:"json"};
import waitSchema from "../../../⏳️unit-waits/🧬️schema/🔣️.json" with {type:"json"};
import diskPolicy from "../../../🧹️disk-watermark/🔣️.json" with {type:"json"};
import sealedSchema from "../../../../🏛️sealed/📊️status/🧬️schema/🔣️.json" with {type:"json"};
import reportSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import hostSchema from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import wardenSchema from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json" with {type:"json"};

const executable=process.env.SEMIO_NATIVE_CAPACITY_CLI,output=process.env.SEMIO_NATIVE_CAPACITY_FIXTURES;
const root=resolve(process.cwd());
const write=(path:string,value:unknown)=>writeFileSync(path,JSON.stringify(value));
const writeAt=(directory:string,name:string,value:unknown)=>write(join(directory,name),value);

test.skipIf(!executable||!output)("the direct capacity CLI matches independent report sections and localized text",async()=>{
 const directory=mkdtempSync(join(output!,"report-")),warden=join(directory,wardenSchema.definitions.Policy.const.directory),session=join(directory,"sessions");
 for(const leaf of ["grants","queue","unit-waits",wardenSchema.definitions.Policy.const.directory,"sessions"])mkdirSync(join(directory,leaf));
 const open=(tree:string,agent:string,weight:number)=>agentSessionAddressV1(openAgentSessionV1(agentSessionStoreV1(session,tree),deriveAgentSessionV1({agent,environment:{},ancestry:[]}),{weight}).session);
 const grantSession=open("0123456789ab","shared",2),waitSession=open("abcdef012345","shared",3);
 open("0123456789ab","other",1);
 const native=(args:string[],environment:NodeJS.ProcessEnv)=>{
  const result=Bun.spawnSync([executable!,"--repo",root,"capacity","status",...args],{env:environment,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  return result.stdout.toString();
 };
 const ajv=new Ajv({strict:false});ajv.addSchema([hostSchema,wardenSchema,diskSchema,waitSchema,sealedSchema]);
 const valid=ajv.compile(reportSchema);
 const base={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"",SEMIO_HOST_CAPACITY_CORES:"",SEMIO_AGENT_SESSION_DIRECTORY:session};
 native(["--json"],{...base,SEMIO_LANGUAGE:"en"});
 for(const [language,part] of [["en","json"],["en","text"],["de","text"]] as const){
  const now=Date.now(),pid=process.pid,bootAtMs=fixture.bootAtMs,admittedAtMs=now-300_000;
  writeAt(directory,"sample.json",{host:{...fixture.sample,atMs:now,counters:"partial"},swappedOutMegabytes:0});
  writeAt(directory,"boot.json",{bootAtMs,uptimeMs:0});
  writeAt(directory,`grants/${fixture.grant.id}.json`,{...fixture.grant,session:grantSession,pid,bootAtMs,admittedAtMs});
  writeAt(directory,`grants/${fixture.grant.id}.format`,{format:hostSchema.definitions.Protocol.const.grantFormat});
  writeAt(directory,`grants/${fixture.grant.id}.stats`,{peakMegabytes:2048,observations:10,deviationMegabytes:0,childlessSinceMs:admittedAtMs,lowSinceMs:admittedAtMs});
  writeAt(directory,"grants/opaque-advice.json",{operation:"command",reservedMegabytes:128,bootAtMs,admittedAtMs,pid});
  writeAt(directory,"queue/pending.json",{pid,arrivedAtMs:now,request:fixture.waiter,session:waitSession,weight:7});
  writeAt(directory,`unit-waits/${pid}.json`,{v:1,pid,atMs:now,rows:[fixture.waitUnit]});
  writeAt(directory,"estimates.json",fixture.estimates);
  writeAt(warden,wardenSchema.definitions.Policy.const.stateFile,{...fixture.warden,pid,atMs:now,lastAlarms:[{...fixture.alarm,pid,atMs:now,host:{availableMegabytes:1000,guardMegabytes:2048,dangerMegabytes:1024,swapOutMegabytesPerSecond:null,pressure:"warn",headroomMegabytes:null,headroomGuardMegabytes:2048,headroomDangerMegabytes:1024}}]});
  writeAt(warden,diskPolicy.state.file,{...fixture.disk,pid,atMs:now,gc:{...fixture.disk.gc,startedMs:now-6000},last:{...fixture.disk.last,startedMs:now-10000,endedMs:now-7000}});
  const environment={...base,SEMIO_LANGUAGE:language};
  const args=part==="json"?["--json"]:[];
  const stdout=native(args,environment),oracle:string[]=[],actual=part==="json"?JSON.parse(stdout):undefined;
  const observedTime=actual===undefined?now:admittedAtMs+actual.idleGrants[0].idleMilliseconds;
  expect(observedTime).toBeGreaterThanOrEqual(now);
  expect(observedTime).toBeLessThanOrEqual(Date.now());
  if(actual!==undefined&&actual.host.atMs!==now)writeAt(directory,"sample.json",{host:actual.host,swappedOutMegabytes:0});
  if(part==="json"){
   const detail=JSON.parse(native(["--charges","--json"],environment));
   const validDetail=ajv.compile({definitions:reportSchema.definitions,$ref:"#/definitions/ChargesReport"});
   expect(validDetail(detail),JSON.stringify(validDetail.errors)).toBe(true);
   expect(detail.grantCharges.rows.some((row:{id:string})=>row.id===fixture.grant.id)).toBe(true);
   expect(detail.grantCharges.rows.length).toBeLessThanOrEqual(hostSchema.definitions.Protocol.const.maximumChargeRows);
  }

  expect(await runCapacityCommandV1(["status",...args],{directory,environment,now:()=>observedTime,write:line=>oracle.push(line)})).toBe(0);
  if(part==="json"){
   expect(valid(actual),JSON.stringify(valid.errors)).toBe(true);
   expect(actual).toEqual(JSON.parse(oracle.join("\n")));
   expect(Object.keys(actual)[0]).toBe("disk");
   expect(actual.idleGrants).toHaveLength(1);
   expect(actual.disk.gc.state).toBe("running");
   expect(actual.warden.others).toHaveLength(1);
   expect(actual.sessions).toHaveLength(2);
   expect(actual.sessions.map((session:{shareBasisPoints:number})=>session.shareBasisPoints)).toEqual([3000,4500]);
   expect(actual.unitWaits).toHaveLength(1);
  }else expect(stdout).toBe(oracle.join("\n")+"\n");
 }
});

test.skipIf(!executable||!output)("malformed optional publications remain untouched and yield the same empty sections",async()=>{
 const directory=mkdtempSync(join(output!,"report-fault-")),warden=join(directory,wardenSchema.definitions.Policy.const.directory),now=Date.now();
 mkdirSync(warden);mkdirSync(join(directory,"unit-waits"));
 writeAt(directory,"sample.json",{host:{...fixture.sample,atMs:now},swappedOutMegabytes:0});
 const bad={[join(warden,wardenSchema.definitions.Policy.const.stateFile)]:"[",[join(warden,diskPolicy.state.file)]:JSON.stringify({...fixture.disk,atMs:0,pid:process.pid}),
  [join(directory,"estimates.json")]:JSON.stringify({version:1,measure:"footprint",classes:{"bad key":null}}),
  [join(directory,"unit-waits",`${process.pid}.json`)]:JSON.stringify({v:1,pid:process.pid,atMs:now,rows:[{...fixture.waitUnit,reason:"invalid"}]})};
 for(const [path,value] of Object.entries(bad))writeFileSync(path,value);
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"",SEMIO_HOST_CAPACITY_CORES:""};
 const processResult=Bun.spawnSync([executable!,"--repo",root,"capacity","status","--json"],{env:environment,stdout:"pipe",stderr:"pipe"});
 expect(processResult.exitCode,processResult.stderr.toString()).toBe(0);
 const actual=JSON.parse(processResult.stdout.toString()),oracle:string[]=[];
 expect(await runCapacityCommandV1(["status","--json"],{directory,environment,now:()=>now,write:line=>oracle.push(line)})).toBe(0);
 expect(actual).toEqual(JSON.parse(oracle.join("\n")));
 expect(actual).toMatchObject({disk:null,warden:null,sessions:[],unitWaits:[],estimates:{version:1,classes:{}}});
 for(const [path,value] of Object.entries(bad))expect(await Bun.file(path).text()).toBe(value);
});

test("the bounded charge response distinguishes full totals from returned rows",()=>{
 const db=new Database(":memory:");
 const fixture=chargeFixture;
 const sum=db.query("select sum(?1) as committedMegabytes,sum(?1-case when value%2=0 then ?2 else 0 end) as unrealizedMegabytes from json_each(?3)").get(fixture.reserved,fixture.known,JSON.stringify(Array.from({length:fixture.active},(_,i)=>i)));
 db.close();
 expect(sum).toEqual({committedMegabytes:fixture.committed,unrealizedMegabytes:fixture.unrealized});
 const rows=Array.from({length:fixture.limit},(_,i)=>({id:"grant-"+String(i).padStart(2,"0"),basis:"grant",reservedMegabytes:fixture.reserved,creditedMegabytes:i%2===0?fixture.known:null,committedMegabytes:fixture.reserved,unrealizedMegabytes:fixture.reserved-(i%2===0?fixture.known:0)}));
 const detail={sampleAtMs:fixture.sampleAtMs,headroomMegabytes:1000,grantCharges:{decisionAtMs:fixture.decisionAtMs,activeCount:fixture.active,nestedGrants:fixture.nested,lentGrants:fixture.lent,truncated:true,...sum,rows}};
 const ajv=new Ajv({strict:false});ajv.addSchema(hostSchema);
 const valid=ajv.compile({definitions:reportSchema.definitions,$ref:"#/definitions/ChargesReport"});
 expect(valid(detail),JSON.stringify(valid.errors)).toBe(true);
 expect(valid({...detail,grantCharges:{...detail.grantCharges,rows:[...rows,rows[0]]}})).toBe(false);
});

import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {pressureCheckpointV2,createPressureCheckpointsV2} from "../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../../🧪️tests/🎛️policy/🟦️.ts";
const validate=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});
const at=1700000000000,host={totalMegabytes:1000,availableMegabytes:10,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,compressedMegabytes:null,pressure:"critical" as const,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null},decision={level:"danger" as const,trigger:"available" as const,hold:true};
const subject=(pid:number,start:string)=>({id:`s${pid}`,pid,start,kind:"cargo",rank:0,scope:"tree" as const,elapsedSeconds:0,megabytes:100,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false});
const row=(pid:number,parent:number,birthEpochMs:number)=>({pid,parent,birthEpochMs,start:"",elapsedSeconds:0,residentKilobytes:128});
test("same-census ancestry proves birth and treats duplicate or newer parent as unverified",()=>{
 const rows=[row(10,0,at-3000),row(11,10,at-2000),row(12,10,at-1000),row(12,10,at-900),row(13,14,at-3000),row(14,0,at-2000)];
 const grants=[{id:"outer",pid:10,startMs:at-3000,reservedMegabytes:100},{id:"reused",pid:11,startMs:at-4000,reservedMegabytes:90}];
 const record=pressureCheckpointV2({atMs:at,startedAtMs:at-50,host,decision,rows,grants,subjects:[subject(11,""),subject(12,""),subject(13,"") ]},"fixture");
 expect(validate(record),JSON.stringify(validate.errors)).toBe(true);
 expect(record.subjects.find(x=>x.pid===11)?.ownership).toEqual({links:[{grant:0,depth:1}],omitted:0,unverified:true});
 expect(record.subjects.find(x=>x.pid===12)?.ownership).toEqual({links:[],omitted:0,unverified:true});
 expect(record.subjects.find(x=>x.pid===13)?.ownership).toEqual({links:[],omitted:0,unverified:true});
 expect(record.grants.find(x=>x.id==="reused")?.observedStart).toBeNull();
});
test("V2 publication retains the existing coalescing schedule and emits closed records",async()=>{
 const writes:string[]=[];const publish=createPressureCheckpointsV2("/tmp","fixture",async(_path,text)=>{writes.push(text);});
 const input={atMs:at,host,decision,rows:[row(10,0,at-2000)],grants:[{id:"g",pid:10,startMs:at-2000,reservedMegabytes:1}],subjects:[subject(10,"")]};
 await publish(input);await publish({...input,atMs:at+1});expect(writes).toHaveLength(1);
 const record=JSON.parse(writes[0]!);expect(validate(record),JSON.stringify(validate.errors)).toBe(true);expect(record.version).toBe(2);expect(record.subjects[0].ownership.links).toEqual([{grant:0,depth:0}]);
});
test("a process created after the observation began cannot be rescued by a textual start",()=>{
 const birth=at-20,start=new Date(birth).toISOString(),record=pressureCheckpointV2({atMs:at,startedAtMs:at-50,host,decision,rows:[{...row(10,0,birth),start}],grants:[{id:"late",pid:10,startMs:birth,reservedMegabytes:1}],subjects:[subject(10,start)]},"fixture");
 expect(record.grants[0]!.observedStart).toBeNull();
 expect(record.subjects[0]!.ownership).toEqual({links:[],omitted:0,unverified:true});
 expect(record.memory!.unknown.processes).toBe(1);
});
test("duplicate grant identities do not become proof of ownership",()=>{
 const birth=at-2000,grant={id:"duplicate",pid:10,startMs:birth,reservedMegabytes:1},record=pressureCheckpointV2({atMs:at,host,decision,rows:[row(10,0,birth)],grants:[grant,{...grant}],subjects:[subject(10,"")]},"fixture");
 expect(record.subjects[0]!.ownership).toEqual({links:[],omitted:0,unverified:true});
 expect(record.grants.map(item=>item.observedStart)).toEqual([null,null]);
});
test("bounded V2 links and byte trimming preserve omitted associations",()=>{
 const birth=at-2000,rows=[row(10,0,birth)];
 const grants=Array.from({length:20},(_,i)=>({id:`same-${String(i).padStart(2,"0")}`,pid:10,startMs:birth,reservedMegabytes:1000-i}));
 const input={atMs:at,host,decision,rows,grants,subjects:[subject(10,"")]};
 const record=pressureCheckpointV2(input,"fixture"),reversed=pressureCheckpointV2({...input,grants:[...grants].reverse()},"fixture");
 expect(record).toEqual(reversed);expect(validate(record),JSON.stringify(validate.errors)).toBe(true);
 expect(record.subjects[0]!.ownership.links).toHaveLength(schema.definitions.PressureCheckpointPolicy.const.maximumLinks);
 expect(record.subjects[0]!.ownership.omitted).toBe(20-schema.definitions.PressureCheckpointPolicy.const.maximumLinks);
 expect(Buffer.byteLength(JSON.stringify(record))).toBeLessThanOrEqual(schema.definitions.PressureCheckpointPolicy.const.maximumBytes);
});
test("the real observe loop publishes the same-census V2 record",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-v2-"));let tables=0;
 try{
  const birth=at-2000,grant={id:"g",pid:10,startMs:birth,reservedMegabytes:100};
  const census=[{...row(10,0,birth),group:10,memoryKilobytes:128*1024,residentKilobytes:60*1024,stopped:false,command:"cargo"}];
  const loop=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,platform:"win32",code:"fixture",maxTicks:1,workspaces:[],tables:{roots:[],never:[],kinds:[]},grants:()=>[grant],waiters:()=>[],ports:{directory,now:()=>at,mode:()=>"observe",sample:async()=>({...host,availableMegabytes:100}),table:async()=>{tables++;return census;},sleep:async()=>{await Bun.sleep(1);},write:()=>{},signal:()=>{throw Error("observe must not signal");}}});
  expect(loop.ticks).toBe(1);expect(tables).toBe(1);
  let file:string|undefined;for(let i=0;i<30&&!file;i++){file=readdirSync(directory).find(name=>name.startsWith("pressure-checkpoint-")&&name.endsWith(".json"));if(!file)await Bun.sleep(4);}
  expect(file).toBeDefined();const record=JSON.parse(readFileSync(join(directory,file!),"utf8"));
  expect(validate(record),JSON.stringify(validate.errors)).toBe(true);expect(record.version).toBe(2);expect(record.grants[0]).toMatchObject({id:"g",observedStart:new Date(birth).toISOString()});expect(record.memory.managed).toEqual({processes:1,missingResident:0,residentKilobytes:60*1024,overflow:false});
  expect(record.subjects.find((row:{pid:number})=>row.pid===10)?.ownership).toEqual({links:[{grant:0,depth:0}],omitted:0,unverified:false});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readHostProcessRowsV1} from "../../../🧺️unmanaged/🟦️.ts";
import {isHostWardenV1} from "../../🟦️.ts";
import {pressureCheckpointV2} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fold from "./birth-fold.json" with {type:"json"};
import cases from "./memory.json" with {type:"json"};
const host={totalMegabytes:1000,availableMegabytes:10,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,compressedMegabytes:null,pressure:"critical" as const,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null},decision={level:"danger" as const,trigger:"available" as const,hold:true};
const validate=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});
const sample={atMs:10000,startedAtMs:9500,host,decision,subjects:[],grants:[]};
const localStart=(milliseconds:number)=>{
 const date=new Date(milliseconds);
 const [day,month,number,year]=date.toDateString().split(" ");
 return day+" "+month+" "+number+" "+date.toTimeString().slice(0,8)+" "+year;
};
for(const entry of cases)test(entry.name,()=>{
 const rows=entry.rows.map(row=>({pid:row.pid,parent:row.parent,start:row.posix?localStart(row.s!):"",elapsedSeconds:row.posix?Math.floor((sample.atMs-row.s!)/1000):0,...row.posix?{}:{birthEpochMs:row.s},residentKilobytes:row.r}));
 const subjects=entry.subjects.map(pid=>({id:"private"+pid,pid,kind:"cargo",rank:0,scope:"tree" as const,elapsedSeconds:0,megabytes:1,start:rows.find(row=>row.pid===pid)!.start,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false}));
 const grants=entry.grants.map((row,index)=>({id:"private"+index,pid:row.pid,startMs:row.birth,reservedMegabytes:1}));
 const checkpoint=pressureCheckpointV2({...sample,rows,subjects,grants},"fixture");
 const expected=entry.want===null?null:Object.fromEntries(Object.entries(entry.want).map(([category,[processes,missingResident,residentKilobytes,overflow]])=>[category,{processes,missingResident,residentKilobytes,overflow}]));
 expect(checkpoint.memory).toEqual(expected);
 expect(validate(checkpoint),JSON.stringify(validate.errors)).toBe(true);
 expect(JSON.stringify(checkpoint.memory)).not.toContain("private");
 if(checkpoint.memory){
  expect(validate({...checkpoint,memory:{...checkpoint.memory,command:"private"}})).toBe(false);
  expect(validate({...checkpoint,memory:{...checkpoint.memory,managed:{...checkpoint.memory.managed,pid:42}}})).toBe(false);
 }
 const {memory,...retained}=checkpoint;
 expect(validate(retained)).toBe(true);
});
test("an over-bound census returns unavailable without inventing zero memory",()=>{
 const maximum=schema.definitions.PressureCheckpointPolicy.const.maximumCensusRows;
 const rows=Array.from({length:maximum+1},(_,pid)=>({pid:pid+1,parent:0,start:"",birthEpochMs:100,elapsedSeconds:0,residentKilobytes:1}));
 const checkpoint=pressureCheckpointV2({...sample,rows},"fixture");
 expect(checkpoint.memory).toBeNull();
 expect(validate(checkpoint)).toBe(true);
});
test("Windows projects sampled working-set KiB independently of its admission charge",async()=>{
 const rows=await readHostProcessRowsV1("win32",{
  memory:()=>{throw Error("the census must not sample host memory again");},
  processes:()=>({known:true,unreadable:1,rows:[
   {pid:5,parent:0,name:"private",commandLine:null,workingSetBytes:32768,privateBytes:65536,birthEpochMs:100},
   {pid:6,parent:0,name:"unreadable",commandLine:null,workingSetBytes:null,privateBytes:null,birthEpochMs:null},
  ]}),
 });
 expect(rows.map(({kilobytes,residentKilobytes})=>[kilobytes,residentKilobytes])).toEqual([[64,32],[0,undefined]]);
 expect(isHostWardenV1("ProcessRow",{pid:5,parent:0,group:5,memoryKilobytes:64,residentKilobytes:32,stopped:false,elapsedSeconds:0,start:"",command:"fixture",birthEpochMs:100})).toBe(true);
});

test("repeated local time is attributed only to the birth consistent with the sampled age",()=>{
 const before=process.env.TZ;
 try{
  process.env.TZ=fold.timezone;
  expect(localStart(fold.earlier)).toBe(localStart(fold.later));
  const rows=[{pid:20,parent:0,start:localStart(fold.later),elapsedSeconds:fold.elapsedSeconds,residentKilobytes:1}];
  const grants=[{pid:20,id:"earlier",startMs:fold.earlier,reservedMegabytes:1},{pid:20,id:"later",startMs:fold.later,reservedMegabytes:1}];
  const checkpoint=pressureCheckpointV2({...sample,atMs:fold.sample,startedAtMs:fold.sample,rows,grants},"fixture");
  expect(checkpoint.grants.map(grant=>[grant.id,grant.observedStart!==null])).toEqual(fold.expected);
  const uncertain=pressureCheckpointV2({...sample,atMs:fold.sample,startedAtMs:fold.earlier,rows,grants},"fixture");
  expect(uncertain.grants.every(grant=>grant.observedStart===null)).toBe(true);
 }finally{
  if(before===undefined)delete process.env.TZ;
  else process.env.TZ=before;
 }
});

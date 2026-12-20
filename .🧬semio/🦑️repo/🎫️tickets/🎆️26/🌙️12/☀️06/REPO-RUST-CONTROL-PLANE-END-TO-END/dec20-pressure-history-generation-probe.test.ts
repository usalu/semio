import {expect,test} from "bun:test";
import Ajv from "ajv";
const fixture=await Bun.file("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/generations.json").json() as Array<{name:string;version:number;subject:string;grant:string;memory:string;valid:boolean}>;
const schema=await Bun.file("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json").json();
const validate=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});
const empty={processes:0,missingResident:0,residentKilobytes:0,overflow:false};
const aggregate={managed:{...empty,processes:1,residentKilobytes:30},unmanaged:empty,unknown:empty};
const required=["id","parentId","observedStart"] as const;
for(const item of fixture)test(item.name,()=>{
 const subject={pid:25,start:null,kind:"cargo",scope:"process",megabytes:1,residentMegabytes:null,...item.subject==="v2"?{ownership:{links:[],omitted:0,unverified:true}}:{}};
 const grant={pid:25,startMs:null,reservedMegabytes:1};
 if(item.grant!=="plain"&&item.grant!=="empty"){
  const missingKey=({"no-start":"observedStart","no-id":"id","no-parent":"parentId"} as Record<string,string>)[item.grant];
  Object.assign(grant,Object.fromEntries(required.filter(key=>key!==missingKey).map(key=>[key,null])));
 }
 const row={
  version:item.version,atMs:90000,code:"fixture",level:"danger",trigger:"available",hold:true,
  host:{totalMegabytes:16384,availableMegabytes:160,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,compressedMegabytes:null,pressure:"critical",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null},
  subjects:item.subject==="empty"?[]:[subject],omittedSubjects:0,grants:item.grant==="empty"?[]:[grant],omittedGrants:0,
  ...item.memory==="absent"?{}:{memory:item.memory==="null"?null:aggregate},
 };
 expect(validate(row),JSON.stringify(validate.errors)).toBe(item.valid);
});

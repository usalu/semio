import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {wardenCollectorMemoryDangerV1,runHostWardenLoopV1} from "../🔁️loop/🟦️.ts";
import {readWardenHostSampleV1} from "../📡️sample/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "./🎛️policy/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import rows from "./collector-memory.json";
import schema from "./collector-memory.schema.json";

const host=(availableMegabytes:number,pressure:"normal"|"warn"|"critical"="normal")=>({totalMegabytes:16384,availableMegabytes,pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null});
test("collector memory gate matches independent SQLite floor arithmetic",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const db=new Database(":memory:"),query=db.query("select not ?1 or ?2 < 0 or ?2 > ?3 or ?4 = 'critical' or ?5 < min(?6,max(?7,min(?8,cast(?6 * ?9 / 10000 as integer)))) + ?10 as danger"),need=policy.operations.find(x=>x.name==="command")!.fixedMegabytes;
 try{for(const row of rows){const oracle=query.get(+row.known,row.age,policy.wait.sampleMaximumAgeMilliseconds,row.pressure,row.available,16384,policy.memory.floorMinimumMegabytes,policy.memory.floorMaximumMegabytes,policy.memory.floorBasisPoints,need) as {danger:number};expect(Boolean(oracle.danger)).toBe(row.danger);expect(wardenCollectorMemoryDangerV1(host(row.available,row.pressure as "normal"|"warn"|"critical"),{atMs:10000-row.age,availableObserved:row.known},10000,policy)).toBe(row.danger);}}finally{db.close();}
});
test("loop passes unknown, unsafe and recovered samples to the disk controller",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"wm-"));let index=0;const dangers:boolean[]=[];
 try{await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,hostPolicy:policy,maxTicks:3,code:"collector-memory",workspaces:[],grants:()=>[],waiters:()=>[],ports:{directory,now:()=>10000,mode:()=>"enforce",write:()=>{},signal:()=>{throw Error("unexpected signal")},table:async()=>[],sample:async()=>host([16000,5000,6000][index++]!),sampleEvidence:()=>({atMs:10000,availableObserved:index!==1}),sleep:async()=>{}},watermark:{tick:(_mode,options)=>{dangers.push(options?.memoryDanger===true)},busy:()=>false,stop:async()=>{}}});expect(dangers).toEqual([true,true,false]);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("a missing Linux MemAvailable is not mistaken for an observed total",async()=>{
 const probe={platform:"linux" as const,run:async()=>"",load:()=>0,read:async(path:string)=>path==="/proc/self/cgroup"?"":path==="/proc/meminfo"?"MemTotal: 16384000 kB\n":path==="/proc/vmstat"?"pswpout 0\n":null};
 const sample=await readWardenHostSampleV1(policy,probe,undefined,()=>10000,{});expect(sample.evidence.availableObserved).toBe(false);expect(sample.record.host.availableMegabytes).toBe(sample.record.host.totalMegabytes);
});

/** 📖️ A warden that restarts on a code change must never look absent to a reader of older sealed code: the alarm records of the newer code are echoed, not validated, while a state that is broken elsewhere stays unreadable and a stale one is absent.
 * @see ../../🔁️loop/🟦️.ts `readHostWardenStateV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HOST_WARDEN_POLICY_V1,hostWardenHoldsV1,hostWardenSheddingV1} from "../../🟦️.ts";
import {claimHostWardenSubjectV1,readHostWardenClaimsV1,readHostWardenStateV1} from "../../🔁️loop/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const state=(extra:object={},atMs=1_000_000)=>({version:1,atMs,pid:4242,mode:"enforce",code:"c0de",host:{totalMegabytes:16384,availableMegabytes:3000,swapUsedMegabytes:6848,swapOutMegabytesPerSecond:0,compressedMegabytes:7000,pressure:"warn",swapFreeMegabytes:1000,swapVolumeFreeMegabytes:50000},level:"guard",hold:true,guardMegabytes:3276,dangerMegabytes:2048,resumeMegabytes:4096,swapRoomMegabytes:1000,headroomMegabytes:null,headroomGuardMegabytes:0,headroomDangerMegabytes:0,subjects:{count:0,megabytes:0,byKind:{}},suspended:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:1},lastAlarms:[],overhead:{tickMillisecondsP50:1,tickMillisecondsP95:2,cpuBasisPoints:1,residentMegabytes:60},...extra});
const read=(value:unknown,nowMs:number)=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-skew-"));
 try{mkdirSync(join(directory,"warden"));writeFileSync(join(directory,"warden","state.json"),JSON.stringify(value));return readHostWardenStateV1(directory,nowMs);}finally{rmSync(directory,{recursive:true,force:true});}
};

test("alarm records of a newer warden code do not make a running warden look absent",()=>{
 const newer=[{version:99,atMs:1,unknownField:true,trigger:"a-trigger-of-the-future",host:{ownership:"new"}}];
 expect(read(state({lastAlarms:newer}),1_000_100)?.pid).toBe(4242);
 expect(read(state(),1_000_100)?.level).toBe("guard");
});

test("a state broken outside the alarm records, or older than the stale window, stays absent",()=>{
 expect(read(state({level:"panic"}),1_000_100)).toBeNull();
 expect(read(state({hold:"yes"}),1_000_100)).toBeNull();
 expect(read(state(),1_000_000+24*3600*1000)).toBeNull();
 expect(read("not an object",1_000_100)).toBeNull();
});

test("the state reader accepts exactly the inclusive publication window",()=>{
 const now=1_000_000,stale=HOST_WARDEN_POLICY_V1.staleMilliseconds;
 expect(read(state({},now+1),now)?.pid).toBe(4242);
 expect(read(state({},now+stale),now)?.pid).toBe(4242);
 expect(read(state({},now+stale+1),now)).toBeNull();
 expect(read(state({},now),now)?.pid).toBe(4242);
 expect(read(state({},now-stale),now)?.pid).toBe(4242);
 expect(read(state({},now-stale-1),now)).toBeNull();
 expect(read(state({},-1),now)).toBeNull();
 expect(read(state({},now-0.5),now)).toBeNull();
});

test("a caller that takes its time before the warden writes still sees the hold",()=>{
 const before=1_000_000,seen=read(state({level:"danger"},before+7),before);
 expect(seen?.hold).toBe(true);
 expect(hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,seen,8192,before,"run")).toBe(true);
 expect(hostWardenSheddingV1(HOST_WARDEN_POLICY_V1,seen,before)).toBe(true);
});

test("a claim with an owner of any length is written, bounded and read back",()=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-claim-"));
 try{for(const owner of["slice-pool","x".repeat(100_000),"\u0000".repeat(100_000),"🛡️".repeat(50_000)]){
  claimHostWardenSubjectV1(process.pid,{grantMegabytes:512,stopped:false,owner},directory);
  const file=join(directory,"warden",HOST_WARDEN_POLICY_V1.claimsDirectory,`${process.pid}.json`);
  expect(statSync(file).size).toBeLessThanOrEqual(schema.definitions.ClaimPublicationPolicy.const.maximumBytes);
  expect(owner.startsWith(JSON.parse(readFileSync(file,"utf8")).owner)).toBe(true);
  expect(readHostWardenClaimsV1(directory).get(process.pid)?.grantMegabytes).toBe(512);
 }}finally{rmSync(directory,{recursive:true,force:true});}
});

test("an oversized state publication stays absent even if only its alarms exceed the limit",()=>{
 const maximum=schema.definitions.StatePublicationPolicy.const.maximumBytes;
 expect(read(state({lastAlarms:[{newPayload:"x".repeat(maximum)}]}),1_000_100)).toBeNull();
});

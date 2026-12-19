/** 🛰️ The admission of a Cargo build whose compiler units the fleet takes books the orchestrator plus a wrapper per job and hands the child the jobs of the fleet; without a fleet it books the local formula, and it never teaches the class estimates (its tree is the wrapper, not the compiler).
 * @see ../../🦀️cargo-grant/🟦️.ts (`cargoOffloadGrantV1`)
 * @see ../../🦀️cargo-grant/🧪️tests/🛰️offload-grant/🧫️cases.json */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../🟦️.ts";
import {createToolAdmissionV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";
import {CARGO_GRANT_POLICY_V1} from "../../🦀️cargo-grant/🟦️.ts";
import decision from "../🧫️fixtures/🔣️.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"oa-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decision.policy,wait:{...decision.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const sampleOf=(total:number,available:number)=>async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});
const variable=CARGO_GRANT_POLICY_V1.offload.fleetSlotsEnvironment,slotsVariable=CARGO_GRANT_POLICY_V1.offload.localSlotsEnvironment;

const admit=async(fleet:string|undefined,verb:string,available:number)=>{
 const directory=fresh();let row:Record<string,unknown>={},seen:Readonly<{environment:Readonly<Record<string,string>>;jobs:number}>|undefined;
 await createToolAdmissionV1(policy,{directory,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8",...fleet===undefined?{}:{[variable]:fleet}},write:()=>undefined,gate:{sample:sampleOf(65536,available),observe:async()=>0}})(
  {tool:"cargo",operation:"cargo",kind:"build" as const,label:"cargo",arguments:[verb,"-p","x"],cwd:dirname(fileURLToPath(import.meta.url))},
  async grant=>{seen=grant;row=JSON.parse(readFileSync(join(directory,"grants",`${grant.environment.SEMIO_HOST_CAPACITY_GRANT!}.json`),"utf8"));return{status:0};});
 return{row,seen:seen!,estimates:existsSync(join(directory,"estimates.json"))};
};

test("a check on a fleet with 105 free slots books the orchestrator plus a wrapper per job and runs more than 20 jobs",async()=>{
 const {row,seen,estimates}=await admit("105","check",60000);
 expect(seen.jobs).toBe(CARGO_GRANT_POLICY_V1.offload.jobsMaximum);
 expect(seen.environment.CARGO_BUILD_JOBS).toBe(String(seen.jobs));
 expect(Number(seen.environment[slotsVariable])).toBeLessThan(seen.jobs);
 expect(row.reservedMegabytes as number).toBeLessThan(10*CARGO_GRANT_POLICY_V1.typicalUnitMegabytes);
 expect(estimates).toBe(false);
});

test("a host with little free memory is admitted with the reduced start and carries the jobs it has wrappers for",async()=>{
 const {seen}=await admit("105","check",12000);
 expect(seen.jobs).toBeGreaterThanOrEqual(CARGO_GRANT_POLICY_V1.offload.minimumJobs);
 expect(seen.jobs).toBeLessThan(CARGO_GRANT_POLICY_V1.offload.jobsMaximum);
});

test("without a probed fleet, and for a command that runs binaries here, the local formula applies",async()=>{
 const local=await admit(undefined,"check",60000),test=await admit("105","test",60000);
 for(const run of[local,test]){
  expect(run.seen.environment[slotsVariable]).toBeUndefined();
  expect(run.seen.jobs).toBeLessThanOrEqual(10);
 }
});

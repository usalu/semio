/** 🧾️ The quoted ask of `cargo -p <package>` is priced at the peak its own class measured, not at the closure hint (vector shared with the Rust twin in `🚪️selection`).
 * @see ./🧫️fixtures/selection-peak.json (`quote`)
 * @see ../../🦀️cargo-grant/🟦️.ts (`cargoSelectionPeakHintV1`) */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../🟦️.ts";
import {createToolAdmissionV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";
import {cargoUnitMegabytesV1,writeCargoPeakHintV1} from "../../🦀️cargo-grant/🟦️.ts";
import decision from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/selection-peak.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"sq-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decision.policy,wait:{...decision.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const {quote}=fixture,now=Date.now();
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:quote.totalMegabytes,availableMegabytes:quote.totalMegabytes-1000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});

const seed=(directory:string,history:boolean)=>{
 writeCargoPeakHintV1(directory,"metadata",quote.package,quote.closureHintMegabytes);
 if(!history)return;
 const samples=Array.from({length:quote.samples},(_,index)=>({atMs:now-index*1000,ratioBasisPoints:10000,activeMilliseconds:1000,peakAtMilliseconds:500,peakMegabytes:quote.peakMegabytes}));
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"estimates.json"),JSON.stringify({version:1,measure:"footprint",classes:{[`cargo:${quote.verb}:${quote.package}`]:{samples}}}));
};

const quoted=async(history:boolean)=>{
 const directory=fresh();seed(directory,history);let row:Record<string,unknown>={};
 await createToolAdmissionV1(policy,{directory,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},write:()=>undefined,gate:{sample,observe:async()=>0}})(
  {tool:"cargo",operation:"cargo",kind:"build" as const,label:"cargo",arguments:[quote.verb,"-p",quote.package,"-j","1"],cwd:dirname(fileURLToPath(import.meta.url))},
  async grant=>{row=JSON.parse(readFileSync(join(directory,"grants",`${grant.environment.SEMIO_HOST_CAPACITY_GRANT!}.json`),"utf8"));return{status:0};});
 return row;
};

test("a seeded class history prices the ask at its own measured peak plus the margin, never at the closure hint",async()=>{
 const measured=Math.round(quote.peakMegabytes*(10000+policy.estimates.marginBasisPoints)/10000),unit=cargoUnitMegabytesV1(quote.verb);
 const row=await quoted(true);
 expect(row.unitPeakMegabytes).toBe(Math.max(unit,measured));
 expect(row.unitPeakMegabytes as number).toBeLessThan(quote.closureHintMegabytes);
});

test("without a class history the ask keeps the closure hint",async()=>{
 const row=await quoted(false);
 expect(row.unitPeakMegabytes).toBe(Math.max(cargoUnitMegabytesV1(quote.verb),quote.closureHintMegabytes));
});

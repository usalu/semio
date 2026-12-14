import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {deferAutomaticRustRetirementV1} from "../🟦️.ts";

test("automatic Rust deferral respects mount, floor and terminal continuation",()=>{const db=new Database(":memory:");try{for(const row of cases){const oracle=db.query("SELECT CASE WHEN ?=0 AND ?=1 AND ? IS NOT NULL AND ?>=? THEN 1 ELSE 0 END AS yes").get(Number(row.pending),Number(row.mounted),row.free,row.free,row.floor) as {yes:number};expect(Boolean(oracle.yes)).toBe(row.defer);expect(deferAutomaticRustRetirementV1(row)).toBe(row.defer);}}finally{db.close();}});


test("task deferral checks actual issued mounted receiver and closes it",async()=>{
 const {readFileSync}=await import("node:fs"),source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function deferUsableRustTaskRegrowV1"),end=source.indexOf("\n}",start)+2;
 expect(start).toBeGreaterThan(0);const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end).replace(/^export /u,""));
 for(const row of [{pending:true,free:9,fail:false,want:false,opens:0},{pending:false,free:6,fail:false,want:true,opens:1},{pending:false,free:5,fail:false,want:false,opens:1},{pending:false,free:9,fail:true,want:false,opens:1}]){
  const events:string[]=[],invocation={capabilities:{}},control={},budget={partitions:{rust:{directory:"/repo/rust",filesystemBytes:100,capacityBytes:101}}};
  const ports={requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},requireNativeStorageRootCapabilityV1:()=>({root:"/repo"}),callerOriginalRootV1:()=>"/repo",repositoryCacheBudgetV1:()=>budget,nativeRecomputableRetirementPendingV1:()=>row.pending,repositoryLeaseDirectoryV1:()=>"/leases",openExistingNativePlatformImageV1:async(options:any,mode:string)=>{events.push("open");expect(options.control).toBe(control);expect(mode).toBe("mounted");if(row.fail)throw Error("not mounted");return {root:"/image",recheck:async()=>{events.push("recheck")},close:async()=>{events.push("close")}};},nativeStatfsSyncV1:()=>({bavail:row.free,bsize:1}),deferAutomaticRustRetirementV1,cachePolicy:{elastic:{rust:{pressureFreeBytes:6}}}};
  const run=new Function(...Object.keys(ports),code+";return deferUsableRustTaskRegrowV1;")(...Object.values(ports));expect(await run(invocation,control)).toBe(row.want);expect(events.filter(v=>v==="open")).toHaveLength(row.opens);if(row.opens&&!row.fail)expect(events).toEqual(["open","recheck","close"]);
 }
});

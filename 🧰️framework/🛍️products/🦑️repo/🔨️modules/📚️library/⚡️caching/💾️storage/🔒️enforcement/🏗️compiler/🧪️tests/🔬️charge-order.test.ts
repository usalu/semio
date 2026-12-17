import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import cases from "./🔣️charge-order.json" with {type:"json"};

test("compiler charge never waits on the journal with the receipt lease held",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function repositoryCompilerReservationV1"),end=source.indexOf("\n/** ",start),code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end).replace(/^export /u,""));
 const db=new Database(":memory:");
 try{for(const row of cases){
  let held=false,published=false,receipt=row.receipt===null?undefined:JSON.stringify({version:1,mode:"prototype",allocation:row.receipt,owner:"repo:compiler:prototype",bytes:10}),temporary="";
  const check=()=>{if(held)throw Error("journal entered with receipt lease held");},allocation={id:row.allocation,owner:"repo:compiler:prototype",kind:"compiler-workspace",bytes:10,phase:"committed"},storage={allocation,recheck:async()=>check(),commit:async()=>check()};
  const names=["checkResourceLeaseControl","readBuildMode","requireNativeStoragePathV1","join","acquireQueuedResourceLease","randomBytes","existsSync","lstatSync","readFileSync","validateJsonSchemaSubset","schema","observeNativeStorageStateV1","recoverNativeStorageReservationV1","acquireNativeStorageV1","acquireNativeStorageOwnerV1","writeFileSync","openSync","fsyncSync","closeSync","renameSync","rmSync"];
  const run=new Function(...names,code+";return repositoryCompilerReservationV1")(()=>{},(x:unknown)=>x,(_root:string,path:string)=>path,(...parts:string[])=>parts.join("/"),async()=>{if("late" in row&&row.late)receipt=JSON.stringify({version:1,mode:"prototype",allocation:row.late,owner:"repo:compiler:prototype",bytes:10});held=true;return{release:()=>{held=false;}};},()=>({toString:()=>"token"}),(path:string)=>path.endsWith(".json")&&receipt!==undefined,()=>({isFile:()=>true,isSymbolicLink:()=>false,nlink:1,size:100}),()=>receipt,()=>[],{},async()=>{check();return{allocations:[]};},async()=>{check();return storage;},async()=>{check();return storage;},async(options:{expectedAllocation?:string})=>{check();if(options.expectedAllocation!==undefined&&options.expectedAllocation!==row.allocation)throw Error("identity mismatch");return storage;},(_path:string,text:string)=>{temporary=text;},()=>1,()=>{},()=>{},()=>{receipt=temporary;published=true;},()=>{});
  const image={root:"/image",port:{},recheck:async()=>check()},policy={leaseDirectory:"/leases",maximumWorkspaceBytes:10},control={signal:new AbortController().signal};let refused=false;
  try{await run(image,policy,"prototype",control,"caseMode" in row?row.caseMode:undefined);}catch{refused=true;}
  const oracle=db.query("SELECT (coalesce(?1,?2) IS NOT NULL AND coalesce(?1,?2) <> ?3) AS refused, (coalesce(?1,?2) IS NULL) AS publishes").get(row.receipt,("late" in row?row.late:null) ?? null,row.allocation) as {refused:number;publishes:number};
  expect(refused,row.name).toBe(Boolean(oracle.refused));expect(published,row.name).toBe(Boolean(oracle.publishes));expect(refused,row.name).toBe(row.refused);expect(published,row.name).toBe(row.publishes);expect(held,row.name).toBe(false);
  if(published){const expected="caseMode" in row?row.caseMode:null;const stored=db.query("SELECT json_extract(?, '$.caseMode') AS mode").get(receipt!) as {mode:string|null};expect(stored.mode,row.name).toBe(expected);}
 }}finally{db.close();}
});

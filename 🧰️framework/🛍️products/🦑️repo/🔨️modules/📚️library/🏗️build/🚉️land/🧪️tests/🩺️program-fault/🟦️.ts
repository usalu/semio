import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1,landTestFilesV1,landTestRowsV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";

const FILE="lib/🧪️tests/one.ts";
const faultRow={file:FILE,status:"not-run",notRun:"fault",fault:{exitCode:null,signal:"SIGKILL"},error:"the test program ended without any test result",tail:""};

test("a fault row is not verified: no failure, nothing expired, no line of a red",()=>{
 expect(landTestRowsV1({files:[faultRow]})).toEqual({lines:[],failures:[],notVerified:[{file:FILE,missing:faultRow.error,fault:true}],expired:[]});
});

const changeset={stage:{version:1,id:"fault",lane:"T1",title:"fault",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=1;\n")]])} as unknown as LandChangesetV1;
const gate=async(tests:NonNullable<LandGatePortsV1["tests"]>)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-program-fault-"));
 try{
  for(const file of ["lib/a.ts",FILE]){mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),"export const a=1;\n");}
  const rows=await landRunGatesV1({root:directory,overlay:directory,cacheDirectory:join(directory,"cache"),changeset,language:"en",bench:false},{affected:async()=>[FILE],rust:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0,tests});
  return rows.find(row=>row.id==="tests")!;
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("a gate with only a fault row is unverified, neither green nor red",async()=>{
 const rows=landTestRowsV1({files:[faultRow]});
 const row=await gate(async()=>({passed:false,...rows}));
 expect(row).toMatchObject({status:"unverified",verdict:"unverified",notVerified:[FILE]});
});

test("a real failure beside a fault row stays red",async()=>{
 const rows=landTestRowsV1({files:[faultRow,{file:"lib/🧪️tests/two.ts",status:"failed",error:"(fail) t [1ms]"}]});
 const row=await gate(async()=>({passed:false,...rows}));
 expect(row.status).toBe("failed");
});

test("the file runner never reports a pass for a program without a result",async()=>{
 const outcome=await landTestFilesV1({overlay:tmpdir(),machineRoot:tmpdir(),state:tmpdir(),files:[FILE],language:"en",notice:()=>{}} as never,{run:async(_root:unknown,_args:unknown,_environment:unknown,write:(line:string)=>void)=>{write(JSON.stringify({files:[faultRow]}));return 3;}} as never);
 expect(outcome.passed).toBe(false);
 expect(outcome.failures).toEqual([]);
});

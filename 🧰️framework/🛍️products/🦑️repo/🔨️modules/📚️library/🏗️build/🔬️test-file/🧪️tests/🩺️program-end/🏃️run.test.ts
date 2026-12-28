import {expect,test} from "bun:test";
import {resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {readTestFileTablesV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileRouteV1} from "../../🟦️.ts";
import {runTestFileRoutesV1,type TestFileRunPortsV1} from "../../🏃️run/🟦️.ts";

const root=resolve(process.env.SEMIO_WORKSPACE_ROOT??resolve(import.meta.dirname,"../../../../../../../../.."));
const rules=policy as TestFilePolicyV1,lines:string[]=[];
const base:TestFileRunPortsV1={notice:line=>{lines.push(line);},ensureWarden:()=>{}};
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";

test("a suite tool that cannot be provisioned leaves the file unverified, never failed",async()=>{
 const tables=readTestFileTablesV1(root,rules),asked:string[]=[];
 const route={file:library+"🌐️remote-execution/🚀️offload/🔌️client/🧪️tests/digest.test.ts",mode:"suite",table:"build",suite:"build-remote-execution",runsOnHost:true,budgetMs:300000} as unknown as TestFileRouteV1;
 const needs={platform:process.platform,present:async()=>[],provision:async(ids:readonly string[])=>{asked.push(...ids);},system:async()=>true,condition:async()=>true};
 const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{...base,tables,needs});
 expect(asked).toContain("bazel");
 expect(result.status).toBe("incomplete");
 expect(result.files[0]!.status).toBe("skipped");
 expect(result.files[0]!.unverified).toContainEqual({kind:"managed",id:"bazel"});
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
});

test("a tool that does not fit on this machine is never installed: the file is unverified with the tool missing, never failed",async()=>{
 const tables=readTestFileTablesV1(root,rules),asked:string[]=[];
 const route={file:library+"🌐️remote-execution/🚀️offload/🔌️client/🧪️tests/digest.test.ts",mode:"suite",table:"build",suite:"build-remote-execution",runsOnHost:true,budgetMs:300000} as unknown as TestFileRouteV1;
 for(const short of ["disk 900/2560 MB","memory 100/2560 MB"]){
  lines.length=0;
  const needs={platform:process.platform,present:async()=>[],provision:async(ids:readonly string[])=>{asked.push(...ids);},system:async()=>true,condition:async()=>true,room:()=>short};
  const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{...base,tables,needs});
  expect(result.files[0]).toMatchObject({status:"skipped",unverified:[{kind:"managed",id:"bazel"}]});
  expect(result.files[0]!.error).toContain("bazel");
  expect(result.status).toBe("incomplete");
  expect(lines.join("\n")).toContain(short);
 }
 expect(asked).toEqual([]);
});

const cargo=(run:NonNullable<TestFileRunPortsV1["runSelection"]>)=>runTestFileRoutesV1(root,[{file:library+"🔬️test-file/🧪️tests/🩺️program-end/🟦️.ts",mode:"cargo",runner:"cargo",table:null,suite:"cargo",runsOnHost:true,budgetMs:30000,selection:{program:"cargo",arguments:[],crate:"x",kind:"lib",target:"x"}} as unknown as TestFileRouteV1],{bail:false,json:true,language:"de"},{...base,tables:new Map(),runSelection:run});

test("a program that ends without a result is a typed fault with its exit code and signal",async()=>{
 lines.length=0;
 const result=await cargo(async()=>{throw Object.assign(Error("the program was killed"),{signal:"SIGKILL"});});
 expect(result.files[0]).toMatchObject({status:"not-run",notRun:"fault",fault:{exitCode:null,signal:"SIGKILL"}});
 expect(result.status).toBe("incomplete");
 expect(result.counts.failed).toBe(0);
 expect(lines.join("\n")).toContain("the program was killed");
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
});

test("a compile error stays a failed test and is said in the log",async()=>{
 lines.length=0;
 const result=await cargo(async()=>{process.stderr.write("error[E0308]: mismatched types\n");throw Object.assign(Error("status 101"),{status:101});});
 expect(result.files[0]!.status).toBe("failed");
 expect(lines.join("\n")).toContain("status 101");
});

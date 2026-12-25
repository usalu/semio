import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {remoteBudgetV1,remoteOperationTableV1,remoteWorkspaceMemoryMegabytesV1} from "../../📐️policy/🟦️.ts";
import {remoteMeasuredRecordV1,remoteRequestMemoryMegabytesV1,remoteWorkspacePeakV1} from "../../📏️measured/🟦️.ts";
import {remoteRunArgumentsV1} from "../../⌨️command/🟦️.ts";
import {checkoutTestMemoRootV1} from "../../../🔬️checkout-test/🔌️client/🟦️.ts";
import fixture from "./🔣️.json";

const table=remoteOperationTableV1(),row=table.get(fixture.operation)!,root=mkdtempSync(join(tmpdir(),"semio-workspace-peak-"));
afterAll(()=>{rmSync(root,{recursive:true,force:true});});

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
});

test("a workspace asks for its learned peak, a new one for the unmeasured megabytes",()=>{
 for(const item of fixture.cases)expect(remoteWorkspaceMemoryMegabytesV1(fixture.operation,item.learned??undefined),String(item.learned)).toBe(item.megabytes);
 expect(remoteWorkspaceMemoryMegabytesV1("leases status",100)).toBeUndefined();
});

test("the worker keeps the learned ask instead of raising it to the catalogue default",()=>{
 const learned=remoteWorkspaceMemoryMegabytesV1(fixture.operation,1900)!;
 expect(learned).toBeLessThan(row.spec.memoryMegabytes);
 expect(remoteBudgetV1(row,{seconds:60,memoryMegabytes:learned}).memoryMegabytes).toBe(learned);
});

test("a finished check teaches its own workspace and no other",()=>{
 const memoRoot=checkoutTestMemoRootV1(root),values={workspace:["a/b"]},record=(exitCode:number,peakMegabytes:number)=>remoteMeasuredRecordV1({root,memoRoot,id:fixture.operation,arguments:values,exitCode,peakMegabytes});
 expect(remoteRequestMemoryMegabytesV1(root,row,values)).toBe(fixture.cases[0]!.megabytes);
 expect(record(137,9000)).toBe(false);
 expect(record(101,3000)).toBe(true);
 expect(remoteWorkspacePeakV1(root,fixture.operation,"a/b")).toBe(3000);
 expect(remoteWorkspacePeakV1(root,fixture.operation,"a/c")).toBeUndefined();
 expect(remoteRequestMemoryMegabytesV1(root,row,values)).toBe(remoteWorkspaceMemoryMegabytesV1(fixture.operation,3000)!);
});

test("the request line asks for the workspace's need",()=>{
 expect(remoteRunArgumentsV1(["run","--on=any","cargo","check","a/new"],table,root)).toMatchObject({memoryMegabytes:fixture.cases[0]!.megabytes,target:{kind:"any",headroomMegabytes:fixture.cases[0]!.megabytes}});
});

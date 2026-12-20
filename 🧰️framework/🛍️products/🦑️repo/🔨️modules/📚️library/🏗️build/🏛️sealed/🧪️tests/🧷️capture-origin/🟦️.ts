/** 🧪️ Contract: a capture that fails on a missing source names the file that required it, never an anonymous row.
 * @see ../../📤️promotion/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import snapshotPolicy from "../../../📸️snapshot/🔣️.json" with {type:"json"};
import {captureFailureRowV1,resolveSealedImplementationV1} from "../../📤️promotion/🟦️.ts";
import {readSealedBlockedV1,sealedEntryOfV1} from "../../🟦️.ts";
import {fixtureEntryV1,makeFixtureWorkspaceV1,testPolicyV1} from "../🧫️fixtures/🟦️.ts";
import cases from "./capture-retry.json" with {type:"json"};

test("a missing required source is blocked under its importer with the request, the edge and the code",()=>{
 const error=Object.assign(new Error("ENOENT: no such file or directory, lstat '/w/a/b'"),{lineage:{request:"a/b/c.ts",origin:{kind:"import",importer:"x/y.ts",specifier:"../a/b/c.ts"},code:"ENOENT"}});
 const row=captureFailureRowV1(error);
 expect(row.path).toBe("x/y.ts");
 expect(row.message.startsWith("ENOENT a/b/c.ts (import ../a/b/c.ts): ")).toBe(true);
 expect(row.message.length).toBeLessThanOrEqual(300);
});
test("an error without a recorded origin keeps the capture row",()=>{
 expect(captureFailureRowV1(new Error("boom"))).toEqual({path:"(capture)",line:0,column:0,message:"boom"});
});

for(const row of cases)test(`missing import retries in ${row.name}`,async()=>{
 const root=makeFixtureWorkspaceV1(),workspace=join(root,"workspace"),receipt=join(root,"receipt.json"),db=new Database(":memory:");
 try{
  mkdirSync(workspace);
  const environment:Record<string,string>={SEMIO_LANGUAGE:"en"};
  if(row.snapshotRoot!==null){
   writeFileSync(receipt,JSON.stringify({mode:"root",liveRoot:join(root,"live"),snapshotRoot:join(root,row.snapshotRoot)}));
   environment[snapshotPolicy.environment.receipt]=receipt;
  }
  const expected=db.query<{attempts:number},[string|null,number]>("SELECT CASE WHEN ?1 = 'workspace' THEN 1 ELSE ?2 END AS attempts").get(row.snapshotRoot,testPolicyV1.captureRounds)!.attempts;
  expect(expected>1).toBe(row.retry);
  let captures=0,waits=0;
  const entry=sealedEntryOfV1(workspace,fixtureEntryV1,testPolicyV1);
  await expect(resolveSealedImplementationV1(workspace,entry,{policy:testPolicyV1,environment,sleep:async()=>{waits++;},capture:async()=>{
   captures++;
   throw Object.assign(Error("ENOENT required.ts"),{code:"ENOENT"});
  }})).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_NONE"});
  expect(captures).toBe(expected);
  expect(waits).toBe(expected-1);
  expect(readSealedBlockedV1(entry)?.transient).toBe(row.retry);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

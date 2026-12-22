import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {startVerdictV1} from "../🟦️.ts";
import {fixtureEntryV1,makeFixtureWorkspaceV1,testPolicyV1} from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import {sealedChangesV1,sealedEntryOfV1,sealedHashV1,sealedTreeOfCaptureV1,writeSealedFileV1} from "../../🟦️.ts";
import cases from "./current-witness.json";

test("current command runs a tree that still matches its capture whatever the capture time and promotes any drift",()=>{
 const root=makeFixtureWorkspaceV1(),db=new Database(":memory:");
 try{
  const path=fixtureEntryV1,store=sealedEntryOfV1(root,path,testPolicyV1),snapshot=JSON.stringify({version:1,root,entry:path,files:[{fixture:path}]}),digest=sealedHashV1(snapshot),loaderText="export {};",loader=sealedHashV1(loaderText),files=[{path,sha256:sealedHashV1(readFileSync(join(root,path)))}],tree=sealedTreeOfCaptureV1(root,files,{directories:[],observations:[]},testPolicyV1);
  expect(tree).toBeDefined();const pointer={version:1,entry:path,digest,loader,bytes:Buffer.byteLength(snapshot),files:1,promotedAtMs:100,previous:[]};
  writeSealedFileV1(store.snapshot(digest),snapshot);writeSealedFileV1(store.loader(loader),loaderText);writeSealedFileV1(store.pointer,JSON.stringify(pointer));
  for(const row of cases){const receipt={version:2,entry:path,digest,loader,createdAtMs:100,capturedAtMs:row.capture,exactSource:true,tree,changes:sealedChangesV1(undefined,files.map(file=>[file.path,file.sha256])),validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0}};writeSealedFileV1(store.receipt(digest),JSON.stringify(receipt));if(row.drift)writeFileSync(join(root,path),"export const drifted=true;\n");const oracle=db.query("select case when ?1 then 'promote' else 'run' end as action").get(row.drift?1:0) as {action:string};expect(oracle.action).toBe(row.action);expect(startVerdictV1(root,store,"sealed",pointer,false,testPolicyV1,false,true,false,row.started).action).toBe(row.action);}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

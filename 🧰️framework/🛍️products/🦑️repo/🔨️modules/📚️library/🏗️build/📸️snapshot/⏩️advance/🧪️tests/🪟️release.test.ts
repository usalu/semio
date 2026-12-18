import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {snapshotAcquireV1,snapshotBaseReadersV1,type SnapshotAdvancePortsV1} from "../🟦️.ts";
import {snapshotCloneTreeV1} from "../../🪟️copy/🟦️.ts";

const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};

test("a command leaves the readers of the persistent snapshot when its lane holds the copy, before it binds its dependencies, so an advance never waits for a link",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-release-")),store=join(directory,"store"),root=join(directory,"live"),base=join(directory,"base");
 try{
  mkdirSync(store,{recursive:true});await storeGateV1.settle(store);
  write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"package.json","{}");
  const seen:{phase:string;readers:number}[]=[];
  const ports:SnapshotAdvancePortsV1&{base:string}={base,store,heavyMembers:[],sleep:async()=>{},feed:async()=>undefined,
   clone:async(source,target,signal)=>{seen.push({phase:"clone",readers:snapshotBaseReadersV1(base,Date.now())});await snapshotCloneTreeV1(source,target,signal);},
   link:async()=>{seen.push({phase:"link",readers:snapshotBaseReadersV1(base,Date.now())});}};
  await snapshotAcquireV1({root,lane:"lane",mode:"root",base,build:true},ports);
  expect(seen).toEqual([{phase:"clone",readers:1},{phase:"link",readers:0}]);
  expect(snapshotBaseReadersV1(base,Date.now())).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

import {afterAll,expect,spyOn,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,openReplicaV1,publishOnceV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-vanished-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("a vanished directory deletes exactly the files below it, found on the stored path bytes: one name is decoded per deleted file, not one per known file",async()=>{
 const store=temp("store"),worktree=temp("a"),files=["a/b/one.txt","a/b/🧬️deep/two.txt","a/bc/kept.txt","a/b.txt","ab/kept.txt","other/a/b/kept.txt",...Array.from({length:500},(_,index)=>`bulk/${index}.txt`)];
 for(const path of files){const file=join(worktree,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,path);}
 const replica=await openReplicaV1({worktree,storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0});
 try{
  await publishOnceV1(replica);
  expect(files.every(path=>replica.files.get(path)?.operation==="put")).toBe(true);
  rmSync(join(worktree,"a","b"),{recursive:true,force:true});
  const names=spyOn(replica.book,"name");
  let decoded:number;
  try{await publishOnceV1(replica,undefined,["a/b"]);decoded=names.mock.calls.length;}finally{names.mockRestore();}
  expect(files.filter(path=>replica.files.get(path)?.operation==="delete").sort()).toEqual(["a/b/one.txt","a/b/🧬️deep/two.txt"]);
  expect(files.filter(path=>replica.files.get(path)?.operation==="put").length).toBe(files.length-2);
  expect(decoded).toBeLessThan(100);
 }finally{await closeReplicaV1(replica);}
},120_000);

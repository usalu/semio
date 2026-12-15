import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendConflictEventV1,conflictedV1,holdsConflictsV1,openConflictsV1,queueResolutionV1,takeResolutionsV1,type ConflictEventV1} from "../📣️conflicts/🔒️holds/🟦️.ts";

const row=(event:ConflictEventV1["event"],hlc:string):ConflictEventV1=>({event,path:"a.txt",hlc,sha256:"s",base:"b",local:"l",reason:"stale-base",held:true,atMs:1});

test("a detected conflict stays open until a resolution of the same incoming event closes it",()=>{
 const worktree=mkdtempSync(join(tmpdir(),"holds-"));
 try{
  expect(conflictedV1(worktree,"a.txt")).toBe(false);
  appendConflictEventV1(worktree,row("conflict-detected","0001"));
  expect(conflictedV1(worktree,"a.txt")).toBe(true);
  appendConflictEventV1(worktree,row("conflict-resolved","0000"));
  expect(openConflictsV1(worktree).size).toBe(1);
  appendConflictEventV1(worktree,row("conflict-detected","0002"));
  appendConflictEventV1(worktree,{...row("conflict-resolved","0002"),choice:"keep-local"});
  expect(conflictedV1(worktree,"a.txt")).toBe(false);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("queued resolutions are taken once, oldest first",()=>{
 const worktree=mkdtempSync(join(tmpdir(),"holds-"));
 try{
  queueResolutionV1(worktree,"a.txt","merge",1);queueResolutionV1(worktree,"b.txt","take-theirs",2);
  expect(takeResolutionsV1(worktree)).toEqual([{path:"a.txt",choice:"merge"},{path:"b.txt",choice:"take-theirs"}]);
  expect(takeResolutionsV1(worktree)).toEqual([]);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("a worktree holds conflicts only when it opted in",()=>{
 const worktree=mkdtempSync(join(tmpdir(),"holds-"));
 try{
  expect(holdsConflictsV1(worktree)).toBe(false);
  mkdirSync(join(worktree,".cache","f","conflicts"),{recursive:true});writeFileSync(join(worktree,".cache","f","conflicts","hold"),"");
  expect(holdsConflictsV1(worktree)).toBe(true);
  appendConflictEventV1(worktree,{...row("conflict-detected","0003"),held:false});
  expect(conflictedV1(worktree,"a.txt")).toBe(false);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

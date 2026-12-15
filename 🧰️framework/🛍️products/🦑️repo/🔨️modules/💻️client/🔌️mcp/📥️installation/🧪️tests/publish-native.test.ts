import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishNativeAfterInstallV1,startGraphServiceAfterInstallV1} from "../🟦️.ts";

test("a machine without a fleet store publishes nothing, says so in both languages and never fails the install",async()=>{
 const base=mkdtempSync(join(tmpdir(),"native-publish-")),binary=join(base,"repo"),lines:string[]=[];
 try{
  writeFileSync(binary,"#!/bin/sh\n");
  expect(await publishNativeAfterInstallV1(binary,"g".repeat(64),join(base,"worktree"),{SEMIO_WORKSPACE_ROOT:join(base,"worktree")},line=>lines.push(line))).toBe(false);
  expect(lines).toHaveLength(1);expect(lines[0]).toContain(" / ");
  expect(lines[0]).toMatch(/no native binary is published|could not be published/u);
  const started:string[][]=[];
  expect(await startGraphServiceAfterInstallV1(async(program,args)=>{started.push([program,...args]);},{},line=>lines.push(line))).toBe(true);
  expect(started).toEqual([["repo","service","host","start"]]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

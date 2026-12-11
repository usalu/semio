import {expect,test} from "bun:test";
import {startGraphServiceAfterInstallV1} from "../🟦️.ts";

test("an install leaves the graph service running through the installed repo and never fails because of it",async()=>{
 const calls:string[][]=[],lines:string[]=[];
 expect(await startGraphServiceAfterInstallV1(async(program,args)=>{calls.push([program,...args]);},{},line=>lines.push(line))).toBe(true);
 expect(calls).toEqual([["repo","service","host","start"]]);
 expect(lines[0]).toContain("Der Graphdienst");
 const failed:string[]=[];
 expect(await startGraphServiceAfterInstallV1(async()=>{throw new Error("timed out");},{},line=>failed.push(line))).toBe(false);
 expect(failed[0]).toContain("timed out");expect(failed[0]).toContain("konnte nach der Installation nicht");
});

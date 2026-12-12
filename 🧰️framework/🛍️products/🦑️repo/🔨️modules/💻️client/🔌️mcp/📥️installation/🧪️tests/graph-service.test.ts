import {expect,test} from "bun:test";
import {startGraphServiceAfterInstallV1} from "../🟦️.ts";

test("an install leaves the graph service running through the installed repo and never fails because of it",async()=>{
 const calls:string[][]=[],lines:string[]=[],envs:NodeJS.ProcessEnv[]=[];
 expect(await startGraphServiceAfterInstallV1(async(program,args,env)=>{calls.push([program,...args]);envs.push(env);},{SEMIO_SEALED_PARTITION_PIN:"pin",SEMIO_SEALED_DOOR_DIGEST:"door",KEEP:"1"},line=>lines.push(line))).toBe(true);
 expect(calls).toEqual([["repo","service","host","start"]]);
 expect(envs[0]?.SEMIO_SEALED_PARTITION_PIN).toBeUndefined();expect(envs[0]?.SEMIO_SEALED_DOOR_DIGEST).toBeUndefined();expect(envs[0]?.KEEP).toBe("1");
 expect(lines[0]).toContain("Der Graphdienst");
 const failed:string[]=[];
 expect(await startGraphServiceAfterInstallV1(async()=>{throw new Error("timed out");},{},line=>failed.push(line))).toBe(false);
 expect(failed[0]).toContain("timed out");expect(failed[0]).toContain("konnte nach der Installation nicht");
});

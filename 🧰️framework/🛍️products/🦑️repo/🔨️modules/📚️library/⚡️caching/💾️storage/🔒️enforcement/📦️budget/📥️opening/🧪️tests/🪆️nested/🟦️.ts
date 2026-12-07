import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";

const lane=process.env.SEMIO_SOURCE_SNAPSHOT!==undefined;

test("a nested repo command inside a snapshot lane shares the live lease store",()=>{
 if(lane)expect(process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT).toMatch(/^\//u);
 const run=spawnSync("repo",["leases","status"],{encoding:"utf8",env:{...process.env,SEMIO_LANGUAGE:"en"},timeout:120000});
 expect(run.stderr+run.stdout).not.toContain("Invalid resource lease database");
 expect(run.status).toBe(0);
 if(lane)expect(run.stdout).toContain("Leases in "+process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT);
});

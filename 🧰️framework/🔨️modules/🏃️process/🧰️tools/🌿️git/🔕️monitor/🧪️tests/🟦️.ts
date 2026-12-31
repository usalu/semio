/** 🔕️ Law: the environment of git switches the monitor off and keeps everything else, as the vectors and the Python oracle say, and git itself then sees it off. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {gitQuietEnvironmentV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("the environment equals the vectors and the oracle",()=>{
 const oracle=JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as unknown[];
 for(const [index,row] of cases.entries()){const got=gitQuietEnvironmentV1(row.given as unknown as Record<string,string>);expect(got,row.name).toEqual(row.expected as never);expect(oracle[index],row.name).toEqual(got);}
});
test("git reads the monitor as off",()=>{expect(spawnSync("git",["config","--get","core.fsmonitor"],{encoding:"utf8",env:gitQuietEnvironmentV1(process.env) as NodeJS.ProcessEnv}).stdout.trim()).toBe("false");});

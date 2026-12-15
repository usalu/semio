/** 🧭️ Contract: the checked-in whole-library program is the one the error count is taken from: it extends the framework TypeScript config, includes the library and the shared worktree and reads no generated or foreign tree.
 * @see ../🧭️tsconfig.json */
import {expect,test} from "bun:test";
import {existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {spawnSync} from "node:child_process";

const config=resolve(import.meta.dir,"../🧭️tsconfig.json"),parsed=JSON.parse(await Bun.file(config).text()) as {extends:string;compilerOptions:{noEmit:boolean};include:string[];exclude:string[]};

test("the config extends an existing base and every include root exists",()=>{
 expect(existsSync(resolve(dirname(config),parsed.extends))).toBe(true);
 expect(parsed.compilerOptions.noEmit).toBe(true);
 for(const pattern of parsed.include)expect(existsSync(resolve(dirname(config),pattern.replace(/\/\*\*\/\*$/u,"")))).toBe(true);
});

test("tsc resolves the program to library and shared-worktree sources only",()=>{
 const shown=spawnSync("bun",["node_modules/.bin/tsc","-p",config,"--listFilesOnly"],{cwd:resolve(import.meta.dir,"../../../../../../../../.."),encoding:"utf8",maxBuffer:1<<28});
 const files=shown.stdout.split("\n").filter(line=>line.includes("/🦑️repo/"));
 expect(files.some(line=>line.includes("/📚️library/"))).toBe(true);
 expect(files.some(line=>line.includes("/🤝️shared-worktree/"))).toBe(true);
 expect(files.some(line=>line.includes("/node_modules/")&&line.includes("/📚️library/"))).toBe(false);
});

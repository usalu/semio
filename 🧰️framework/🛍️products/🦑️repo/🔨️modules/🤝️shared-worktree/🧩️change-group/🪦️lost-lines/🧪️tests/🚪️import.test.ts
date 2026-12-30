/** 🚪️ The self-check of the replica imports every module of the shared worktree inside a process with a foreign command line: no script may run, print or end the process because of it.
 * The complete self-check with the same command lines joins these cases as soon as the text catalogues and schemas of the shared worktree pass it.
 * @see ../../../🛡️resilience/🟦️.ts `selfCheckV1` */
import {expect,test} from "bun:test";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {moduleSourcesV1} from "../../../🛡️resilience/🟦️.ts";

const root=join(import.meta.dirname,"..","..",".."),url=(path:string):string=>JSON.stringify(pathToFileURL(join(root,...path.split("/"))).href);
const scripts=(await moduleSourcesV1(root)).filter(path=>path.endsWith("📜️script.ts")),lines=[["relay"],["self-check","--boot-seconds","5"],["compaction","--apply"]];
const child=(code:string,args:readonly string[]):Readonly<{code:number|null;out:string;error:string}>=>{const run=Bun.spawnSync([process.execPath,"-e",code,"--",...args],{env:{PATH:process.env.PATH??""},stdout:"pipe",stderr:"pipe"});return{code:run.exitCode,out:run.stdout.toString(),error:run.stderr.toString()};};

test("the shared worktree has scripts to check",()=>{expect(scripts.length).toBeGreaterThan(5);});
for(const path of scripts)test(`${path} does nothing when a process with a foreign command line imports it`,()=>{
 for(const args of lines)expect({args,...child(`await import(${url(path)});process.stdout.write("alive")`,args)}).toEqual({args,code:0,out:"alive",error:""});
},60_000);

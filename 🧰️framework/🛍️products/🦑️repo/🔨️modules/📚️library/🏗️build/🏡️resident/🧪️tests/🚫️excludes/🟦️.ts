import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {RESIDENT_EXCLUDES_V1} from "../../⌨️command/🟨️.mjs";

const here=dirname(fileURLToPath(import.meta.url)),source=join(here,"..","..","⌨️command","🟨️.mjs"),oracle=join(here,"🐍️oracle","🐍️.py");

test("the rooted exclusions fit the 8 paths FSEvents takes, so none is silently dropped from the kernel exclusion, and equal an independent reading of the source",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",oracle,source],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const read=JSON.parse(run.stdout).rooted as string[];
 expect([...RESIDENT_EXCLUDES_V1.rooted]).toEqual(read);
 expect(read.length).toBeLessThanOrEqual(8);
 expect(new Set(read).size).toBe(read.length);
});

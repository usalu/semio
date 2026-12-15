/** 🛌️ Contract: oversize images are retired in `idle` mode for the `--idle` flag and for the background run, in `foreground` mode otherwise; an independent Python model plays the same truth table.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cacheImageRetirementModeV1} from "../🟦️.ts";

test("the retirement mode equals the independent model on every combination",()=>{
 const rows=[true,false].flatMap(idle=>[undefined,"","0","1"].map(background=>({idle,background:background??null})));
 const model=`import json,sys
print(json.dumps(["idle" if r["idle"] or r["background"]=="1" else "foreground" for r in json.load(sys.stdin)]))`;
 const run=spawnSync(testPythonV1()??"python3",["-I","-c",model],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as ReturnType<typeof cacheImageRetirementModeV1>[];
 rows.forEach((row,index)=>expect(cacheImageRetirementModeV1(row.idle,row.background??undefined),JSON.stringify(row)).toBe(expected[index]));
});

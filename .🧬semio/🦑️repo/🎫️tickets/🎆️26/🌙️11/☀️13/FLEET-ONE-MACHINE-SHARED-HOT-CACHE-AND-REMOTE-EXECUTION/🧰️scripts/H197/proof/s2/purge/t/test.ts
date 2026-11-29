import {expect,test} from "bun:test";
import {join,dirname} from "node:path";
test("the staged purge fixture equals the independent Python model, its tracked flags equal git ls-files of a real repository and its policy equals the schema",()=>{
 const run=Bun.spawnSync(["python3","-I",join(dirname(import.meta.path),"..","🧪️tests","🧹️purge-generated","🐍️.py"),"check"]);
 expect(String(run.stdout)+String(run.stderr)).toMatch(/\d+ cases, 0 failures/u);
 expect(run.exitCode).toBe(0);
});

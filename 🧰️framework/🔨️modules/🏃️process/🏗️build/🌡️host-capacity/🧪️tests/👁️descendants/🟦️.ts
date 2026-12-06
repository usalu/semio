/** 👁️ Contract: the descendants of a resident daemon are observed without the daemon itself, so a grant it takes for one unit of work is charged what that work holds and nothing while the daemon idles.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {observeDescendantsMegabytesV1} from "../../📡️sampling/🟦️.ts";
import fixture from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,number|null>;})();

for(const item of fixture.cases)test(`descendants: ${item.name} equals the oracle`,async()=>{
 const table=item.rows.map(row=>row.join(" ")).join("\n");
 expect(await observeDescendantsMegabytesV1(item.root,async()=>table,"darwin",undefined,undefined,"resident")).toEqual(expected[item.name]!);
});

test("the cases that matter are fixed in words",()=>{
 expect(expected["a daemon that waits with no child holds nothing for its grant"]).toBe(0);
 expect(expected["a compiler child and its grandchild are charged without the daemon itself"]).toBe(800);
 expect(expected["an exited daemon observes nothing"]).toBeNull();
});

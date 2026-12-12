/** ⏳️ Contract: an admitted request that stood in the machine queue says so in one line of its own, in the language asked for, and says nothing for a wait too short to have written a waiting line. The expected lines come from an independent CPython model.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostQueueWaitedLineV1} from "../../📏️decision/🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));

test("the queue wait line equals the independent model for every case",()=>{
 const done=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(cases))});
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,string|null>;
 for(const row of cases)expect(hostQueueWaitedLineV1(row.language as "en"|"de",row.operation,row.waitedMilliseconds,row.progressMilliseconds)??null,row.name).toBe(expected[row.name]!);
 expect(Object.values(expected).some(value=>value===null)&&Object.values(expected).some(value=>value!==null)).toBe(true);
});

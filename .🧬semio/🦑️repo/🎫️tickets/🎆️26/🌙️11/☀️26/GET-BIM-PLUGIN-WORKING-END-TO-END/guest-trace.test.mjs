import {test} from "node:test";
import assert from "node:assert/strict";
import {instrumentGuestWorker} from "./guest-trace.mjs";

test("diagnostics preserve the worker and identify failed poll",()=>{
 const poll="const raw: unknown = await api.poll(event ? [event] : [], phase === \"read\" && !commandAdmitted ? page : undefined, undefined, budget);";
 const input="}, loadCore);\n"+poll;
 const result=instrumentGuestWorker(input);
 assert.match(result,/loadCore, null, true/);
 assert.match(result,/appId,phase,turn/);
 assert.match(result,/throw error/);
 assert.throws(()=>instrumentGuestWorker(input+poll));
 assert.throws(()=>instrumentGuestWorker("unexpected"));
});

test("exact retained worker accepts both diagnostic insertions",async()=>{
 const {readFile}=await import("node:fs/promises");
 const {transformSync}=await import("node:module");
 const source=await readFile("/Users/ueli/.lv/o/3f08/c/2c410b0e7e21/🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts","utf8");
 const output=instrumentGuestWorker(source);
 assert.notEqual(output,source);
 assert.match(output,/bim-guest-poll-failure/);
});

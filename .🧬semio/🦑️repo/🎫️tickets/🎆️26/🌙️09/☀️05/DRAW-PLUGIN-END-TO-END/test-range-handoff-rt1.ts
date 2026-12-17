/** 🧪 Exercises dormant exact-operation terminal handoff under fast and delayed ordering. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const file = resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts");
const source = readFileSync(file, "utf8"), start = source.indexOf("export class OwnedTerminalHandoffV1"), end = source.indexOf("/** ✅️ Classifies", start);
assert(start >= 0 && end > start);
const helperStart=source.indexOf("export function isSuccessfulTerminalPageV1",end), helperEnd=source.indexOf('\ndeclare module "../🧩️hub/🟦️.ts"',helperStart);
assert(helperStart>=0&&helperEnd>helperStart);
const code = source.slice(start,end).replace("export class","class") + source.slice(helperStart,helperEnd).replace("export function","function") + "\nreturn OwnedTerminalHandoffV1;";
const Handoff = new Function(new Bun.Transpiler({loader:"ts"}).transformSync(code))();
const page = (operation: bigint, generation = 9n, receiver = 0, sequence = 2, attempt = 0) => ({lane:10,token:{receiver,operation,generation,sequence,attempt},payload:new TextEncoder().encode("typed-operation-complete")});
for (const fast of [true,false]) {
 const h = new Handoff(); h.begin(41,0);
 if(fast){h.offer(page(100n));h.complete(41,100n);h.accept(41,{operation:100n,generation:9n});}
 else{h.accept(41,{operation:100n,generation:9n});h.offer(page(100n));h.complete(41,100n);}
 const bytes=h.take(41);assert.equal(new TextDecoder().decode(bytes),"typed-operation-complete");
 assert.throws(()=>h.take(41),/owner mismatch/);assert.throws(()=>h.begin(41,0),/refused/);
 h.begin(42,0);assert.throws(()=>h.accept(42,{operation:100n,generation:10n}),/reservation refused/);
 h.retire(42);
}
const h = new Handoff(2);h.begin(1,0);h.offer(page(3n));h.offer(page(4n));assert.throws(()=>h.offer(page(5n)),/capacity/);
h.complete(1,4n);h.accept(1,{operation:4n,generation:9n});assert.equal(new TextDecoder().decode(h.take(1)),"typed-operation-complete");
const x = new Handoff();x.begin(1,0);assert.throws(()=>x.offer(page(4n,9n,1)),/page refused/);x.accept(1,{operation:4n,generation:9n});
assert.throws(()=>x.offer(page(4n,10n)),/mismatch/);assert.throws(()=>x.complete(2,4n),/owner mismatch/);
x.offer(page(4n));assert.throws(()=>x.offer(page(4n)),/duplicate/);assert.throws(()=>x.take(1),/not ready/);
x.complete(1,4n);assert.throws(()=>x.complete(1,4n),/completion refused/);assert.equal(new TextDecoder().decode(x.take(1)),"typed-operation-complete");
const y = new Handoff();y.begin(1,0);y.offer(page(5n));y.retire(1);y.begin(2,0);y.accept(2,{operation:6n,generation:9n});assert.throws(()=>y.take(2),/not ready/);
console.log("PASS staged dormant handoff ordering, matching, boundedness, collision, one-use and retirement");

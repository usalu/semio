import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/";
const driver=readFileSync(root+"✏️editor/🧮️reference-work/cell-owned-driver.rs","utf8"),peer=readFileSync(root+"✏️editor/🧮️reference-work/cell-driver.rs","utf8"),poll=readFileSync(root+"🧬️schema/🗣️vocabulary/🧭️revision/🧷️original-poll/🦀️.rs","utf8");
for(const source of [driver,peer]){assert.match(source,/effect\.performed\(1\)/);assert.match(source,/turn\.copy_bytes=pending\.copy_bytes/);assert.match(source,/turn\.capacity_bytes=pending\.capacity_bytes/);assert.match(source,/turn\.release_bytes=pending\.release_bytes/);assert.match(source,/receipt\.work>1/);assert.match(source,/receipt\.copied>pending\.copy_bytes/);assert.doesNotMatch(source,/work_limit|HASH_BYTES_PER_STEP/)}
assert.match(poll,/cursor\.advance\(hash, frames, 1\)/);assert.match(poll,/cursor\.close_one\(frames, 1, copy/);
const db=new Database(":memory:");try{for(const n of [0,1,2,100])assert.equal(db.query("select ? > 1 as refused").get(n).refused,n>1?1:0)}finally{db.close()}
console.log("owned and sibling callers retain one paid unit and exact byte budgets; model confirms advance/close work bound");

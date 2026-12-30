import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import cloneDeep from "lodash/cloneDeep.js";
import isEqual from "lodash/isEqual.js";
const f=JSON.parse(readFileSync(new URL("./stock-initial-pair.json",import.meta.url),"utf8"));
const state=cloneDeep(f.initial);
for(const mutation of f.mutations){
  if(mutation.type==="change-curated-item-count") state.curatedCount=mutation.value;
  else if(mutation.type==="change-object-availability") state.availability=mutation.value;
  else throw Error("unknown mutation");
  assert.ok(state.curatedCount<=state.availability);
}
assert.ok(isEqual(state,{curatedCount:f.expected.curatedCount,availability:f.expected.availability}));
assert.deepEqual(f.mutations.map(m=>m.type),["change-curated-item-count","change-object-availability"]);
assert.equal(f.expected.historyEdits,1);assert.equal(f.expected.generationAdvance,1);
console.log("independent lodash pair expectation passed");

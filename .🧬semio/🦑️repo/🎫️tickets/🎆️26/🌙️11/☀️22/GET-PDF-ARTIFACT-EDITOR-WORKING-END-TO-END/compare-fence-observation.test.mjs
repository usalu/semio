import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {assessCompareObservation} from "./compare-fence-observation.mjs";
const cases=JSON.parse(readFileSync(new URL("./compare-observation-cases.json",import.meta.url),"utf8"));
test("real success requires bound terminal and late-attempt evidence",()=>{
  for(const row of cases) assert.deepEqual(assessCompareObservation(row.kind,row.value),row.expect);
});

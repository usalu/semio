import _ from "lodash";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const {cases}=JSON.parse(await readFile(new URL("./🔣️model-owner-coexistence.json",import.meta.url),"utf8"));
for(const row of cases){const result=_.find(row.model,{document:row.document,source:row.current});assert.equal(result?.png ?? null,row.expected,row.id);assert.ok(row.model.length<=1 && row.frames.length<=24,row.id);}
console.log("Model owner coexistence oracle passed.");

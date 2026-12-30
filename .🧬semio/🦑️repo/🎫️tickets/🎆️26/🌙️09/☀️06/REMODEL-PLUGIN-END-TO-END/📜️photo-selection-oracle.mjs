/** 📷️ Independently checks the capture-order sampling fixture using Lodash. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import lodash from "lodash";

const { cases } = JSON.parse(await readFile(resolve(process.argv[2]), "utf8"));
for (const { count, budget, selected, through, shown } of cases) {
  const slots = Math.min(count, budget);
  const groupStarts = lodash.uniq(lodash.times(slots, slot => Math.trunc(slot * (count / slots))));
  const validSelected = selected !== null && lodash.inRange(selected, count);
  const visible = slots && validSelected && !groupStarts.includes(selected)
    ? lodash.sortBy(lodash.initial(groupStarts).concat(selected))
    : groupStarts;
  assert.deepEqual(through ? lodash.without(visible, selected) : visible, shown);
}
console.log(`${cases.length} photo plane selection cases`);

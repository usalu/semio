import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { from, lastValueFrom, scan } from "rxjs";
const root = new URL("../../../../../../../", import.meta.url);
const fixture = new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import/⏱️progress/cases.tsv", root);
for (const row of (await readFile(fixture, "utf8")).trim().split("\n")) {
  const [name, sequence, expected] = row.split("\t");
  const events = sequence.split(",").flatMap(token => token === "p" || token === "c" ? [token] : Array(Number(token.slice(1))).fill(token[0]));
  const result = await lastValueFrom(from(events).pipe(scan((state, event) => {
    if (state.refused || event === "c") return state;
    if (event === "p") return { marker: null, count: 0, refused: false };
    const count = state.marker === event ? state.count + 1 : 1;
    return { marker: event, count, refused: count > 64 };
  }, { marker: null, count: 0, refused: false })));
  assert.equal(result.refused ? "refuse" : "keep", expected, name);
}
console.log("RxJS verified all idle-frontier vectors");

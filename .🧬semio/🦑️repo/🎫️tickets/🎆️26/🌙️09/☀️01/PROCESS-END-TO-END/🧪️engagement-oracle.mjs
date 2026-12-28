import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { clamp, toLower, words } from "lodash-es";

const commands = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands";
const readCases = async path => JSON.parse(await readFile(`${commands}/${path}`, "utf8"));
const aliases = new Map([
  ["zurück", "back"], ["vorwärts", "forward"], ["alle", "all"],
  ["schnitt", "cut"], ["bohrung", "drill"], ["anbau", "attach"],
]);
for (const command of [...aliases.values()]) aliases.set(command, command);

const engagement = await readCases("🎛️engagement/🧪️tests/🔣️.json");
for (const { input, command } of engagement) {
  const [first] = words(toLower(input), /\S+/gu);
  assert.equal(aliases.get(first) ?? "", command, input);
}

const cursor = await readCases("⏱️cursor/🧪️tests/🔬️unit/🔣️.json");
for (const sample of cursor) {
  const next = clamp(sample.steps + sample.delta, 0, sample.steps);
  assert.equal(next === sample.steps ? null : next, sample.cursor, JSON.stringify(sample));
}
console.log(`${engagement.length} command cases and ${cursor.length} cursor cases verified`);

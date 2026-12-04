/** 🧪 Validate platform-aware key chords without starting Firefox. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { firefoxKeyChord } from "./firefox-key-chords.ts";

const cases = JSON.parse(readFileSync(new URL("./firefox-key-chords.json", import.meta.url), "utf8"));
for (const fixture of cases) {
  const expected = fixture.down.map(code => String.fromCodePoint(Number(code)));
  const actions = firefoxKeyChord(fixture.chord, fixture.platform);
  assert.deepEqual(actions, [
    ...expected.map(value => ({ type: "keyDown", value })),
    ...expected.slice().reverse().map(value => ({ type: "keyUp", value })),
  ], `${fixture.platform} ${fixture.chord}`);
}
console.log("Firefox chords matched the five portable key vectors");

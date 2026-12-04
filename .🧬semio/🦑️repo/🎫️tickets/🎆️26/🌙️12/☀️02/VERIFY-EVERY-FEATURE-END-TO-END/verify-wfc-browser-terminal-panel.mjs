import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import fixture from "./wfc-terminal-panel-fixture.json";

const replays = process.argv.slice(2);
assert.ok(replays.length > 0);
const sql = new Database(":memory:");
try {
  const expectedStatus = sql.query("SELECT printf('%s · %s (%d/%d)', ?, ?, ?, ?) AS text");
  for (const replay of replays) {
    assert.match(replay, /^wfc-[a-z0-9-]+-solve(?:-[0-9]+)?$/u);
    for (const [locale, { state, label }] of Object.entries(fixture.locales)) {
      const evidence = await Bun.file(new URL("./🗑️generated/" + replay + "/" + locale + ".json", import.meta.url)).json();
      assert.deepEqual(evidence.errors, []);
      assert.equal(evidence.observations.finalized, expectedStatus.get(state, label, fixture.stage, fixture.stages).text, replay + " " + locale);
    }
  }
  console.log("The displayed WFC terminal statuses match the SQLite reference.");
} finally {
  sql.close();
}

/** 🎛️ A command runs on the person's own chords once they rebound it in Settings. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { commandChordsV1 } from "../../⌨️window-scope/🟦️.ts";
import cases from "./command-chords.cases.json";

for (const row of cases) test(row.name, () => {
  expect(commandChordsV1({ id: row.command, keybindings: row.keybindings }, row.platform, row.overrides)).toEqual(row.expected);
});

test("SQLite independently confirms that an override wins over the manifest", () => {
  const database = new Database(":memory:");
  try {
    for (const row of cases) {
      const chosen = database.query<{ chords: string | null }, [string, string, string, string]>(`
        SELECT coalesce(
          (SELECT value FROM json_each(?1) WHERE key = ?2),
          (SELECT group_concat(json_extract(value,'$.chord'), ',') FROM json_each(?3) WHERE coalesce(json_extract(value,'$.platform'), ?4) = ?4)
        ) AS chords
      `).get(JSON.stringify(row.overrides), row.command, JSON.stringify(row.keybindings), row.platform)!.chords ?? "";
      expect(row.expected).toEqual(chosen.split(",").map((chord) => chord.trim().toLowerCase()).filter(Boolean));
    }
  } finally { database.close(); }
});

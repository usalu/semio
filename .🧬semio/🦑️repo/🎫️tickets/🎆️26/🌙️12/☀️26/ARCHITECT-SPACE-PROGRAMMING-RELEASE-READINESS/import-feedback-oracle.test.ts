import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🔣️.json" with { type: "json" };
import { importFeedbackOwnedV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🛬️import-outcome/🟦️.ts";

test("SQLite independently checks feedback ownership for the neutral cases", () => {
  using db = new Database(":memory:");
  const query = db.query<{ owned: number }, [string]>(`
    SELECT EXISTS (SELECT 1 FROM json_each(?1)
      WHERE length(trim(coalesce(value ->> '$.notify.message', ''))) > 0
         OR (json_type(value, '$.loadDocument.pack') IS NOT NULL AND json_type(value, '$.loadDocument.spr') IS NOT NULL)) AS owned
  `);
  for (const row of fixture.importFeedback) expect(importFeedbackOwnedV1(row.effects), row.id).toBe(Boolean(query.get(JSON.stringify(row.effects))?.owned));
});

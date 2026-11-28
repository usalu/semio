import { expect, test } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { mutationInputUiReport } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/🎛️mutation-input-ui/🟦️.ts";

test("the bim leaves pass the mutation input ui gate", () => {
  const report = mutationInputUiReport("/Users/ueli/Documents/semio", "✏️s/🔌️plugins/🏙️bim");
  const rows = report.diagnostics.map((d) => JSON.stringify(d));
  writeFileSync(join(import.meta.dir, "🗑️generated", "bim-input-gate.txt"), rows.join("\n") + "\n" + JSON.stringify(report.census, null, 1));
  console.log(`diagnostics ${rows.length}`);
  expect(rows.length).toBe(0);
});

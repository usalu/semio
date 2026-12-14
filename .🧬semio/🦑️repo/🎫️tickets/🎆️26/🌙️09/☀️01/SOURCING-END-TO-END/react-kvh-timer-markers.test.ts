import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { transform } from "esbuild";
import cases from "./react-kvh-timer-markers.json" with { type: "json" };
import { managedTimerSettlementMarker } from "./react-managed-kvh-trace.ts";

for (const row of cases) {
  test(row.label, () => {
    if (row.accept) expect(managedTimerSettlementMarker(row.body)).toBe(row.body);
    else expect(() => managedTimerSettlementMarker(row.body)).toThrow("timer settlement");
  });
}

test("SQLite counts the complete canonical marker forms", () => {
  using db = new Database(":memory:");
  const count = db.query<{ matches: number }, [string, string, string]>(`
    SELECT (length(?1) - length(replace(?1, ?2, ''))) / length(?2)
         + (length(?1) - length(replace(?1, ?3, ''))) / length(?3) AS matches
  `);
  for (const row of cases) expect(count.get(row.body, cases[0]!.body, cases[1]!.body)?.matches === 1).toBe(row.accept);
});

test("production timer delivery survives the pinned JavaScript transform", async () => {
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts";
  const source = await readFile(path, "utf8");
  const { code } = await transform(source, { loader: "ts", target: "esnext" });
  expect(managedTimerSettlementMarker(source)).toBe(cases[0]!.body);
  expect(managedTimerSettlementMarker(code)).toBe(cases[1]!.body);
});

import { expect, test } from "bun:test";
import { readdirSync, readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { parseInputUi } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🛂️manifest/🧬️schema/🟦️.ts";
const root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
test("every x-semio-ui annotation of the bim leaves is well formed", () => {
  const bad: string[] = [];
  let count = 0;
  const walk = (node: unknown, where: string): void => {
    if (Array.isArray(node)) node.forEach((item) => walk(item, where));
    else if (node !== null && typeof node === "object") {
      const record = node as Record<string, unknown>;
      if ("x-semio-ui" in record) {
        count += 1;
        try { parseInputUi(record["x-semio-ui"]); } catch (error) { bad.push(`${where}: ${String(error).slice(0, 160)}`); }
      }
      for (const value of Object.values(record)) walk(value, where);
    }
  };
  for (const dir of readdirSync(root)) {
    const file = join(root, dir, "🧬️schema", "🔣️.json");
    if (existsSync(file)) walk(JSON.parse(readFileSync(file, "utf8")), dir);
  }
  console.log(`annotations ${count} bad ${bad.length}`, bad.slice(0, 5));
  expect(bad).toEqual([]);
});

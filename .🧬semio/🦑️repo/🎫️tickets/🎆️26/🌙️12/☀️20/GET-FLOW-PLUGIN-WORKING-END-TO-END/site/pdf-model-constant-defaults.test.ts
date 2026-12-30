import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model";
const owners: Record<string, string> = { "object-model": "🔗️object-model", navigation: "🎯️navigation", "document-metadata": "📄️document-metadata" };
const cases = JSON.parse(readFileSync(new URL("./pdf-model-constant-defaults.json", import.meta.url), "utf8")) as Array<{owner:string;name:string;expected:number|boolean}>;

test("PDF authored primitive defaults are constant and preserve their fixture values", () => {
  const db = new Database(":memory:");
  const oracle = db.query("SELECT ?1 AS value");
  for (const c of cases) {
    const source = readFileSync(root + "/" + owners[c.owner] + "/🦀️.rs", "utf8");
    const match = source.match(new RegExp("\\bconst\\s+fn\\s+" + c.name + "\\(\\)\\s*->\\s*(?:u32|i32|bool)\\s*\\{\\s*(-?\\d+|true|false)\\s*\\}"));
    expect(match).not.toBeNull();
    const actual = match![1] === "true" ? true : match![1] === "false" ? false : Number(match![1]);
    expect(actual).toBe(c.expected);
    expect((oracle.get(Number(actual)) as {value:number}).value).toBe(Number(c.expected));
  }
  db.close();
});

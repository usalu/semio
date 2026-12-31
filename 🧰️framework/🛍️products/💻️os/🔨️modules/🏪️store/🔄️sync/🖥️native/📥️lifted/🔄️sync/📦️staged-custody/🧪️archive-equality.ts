import { test, expect } from "bun:test";
import Ajv from "ajv";

test("source custody requires every operation field to survive archive projection", async () => {
  const cases = await Bun.file(new URL("./🧪️archive-equality.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️archive-equality.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const same = Bun.deepEquals(row.expected, row.persisted);
    expect(same).toBe(row.same);
    const grouped = typeof row.expected.tool === "string" && /^.+#original-media$/.test(row.expected.tool);
    expect(same && !grouped).toBe(row.releasable);
  }
  const source = await Bun.file(new URL("./🦀️.rs", import.meta.url)).text();
  expect(source).toContain("envelope == expected");
  expect(source).toContain("!expected.transaction.as_ref().is_some_and");
});

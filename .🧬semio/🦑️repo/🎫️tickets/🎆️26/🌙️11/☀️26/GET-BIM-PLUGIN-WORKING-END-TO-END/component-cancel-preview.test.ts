import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import cases from "./component-cancel-preview.cases.json";

test("cancelled pointer stays absent through options until a fresh pointer arrives", () => {
  using db = new Database(":memory:");
  const next = db.query("select case when ?1 = 'move' then 1 when ?1 in ('lost','escape') then 0 else ?2 end as pointer");
  for (const row of cases) {
    let pointer = 0;
    const visible = row.events.map(event => {
      pointer = (next.get(event, pointer) as {pointer:number}).pointer;
      return !!pointer;
    });
    expect(visible).toEqual(row.visible);
  }
  const review = JSON.parse(readFileSync(new URL("./🗑️generated/component-cancel-preview-review.json", import.meta.url), "utf8"));
  const source = readFileSync(new URL("./🗑️generated/sheet-objects/" + review.changes[0].after, import.meta.url), "utf8");
  for (const event of ["Escape", "Lost"]) {
    const branch = source.split("ToolEvent::" + event + " => {")[1]?.split("}")[0];
    expect(branch).toContain("self.last = None;");
    expect(branch).toContain("self.hover = None;");
  }
});

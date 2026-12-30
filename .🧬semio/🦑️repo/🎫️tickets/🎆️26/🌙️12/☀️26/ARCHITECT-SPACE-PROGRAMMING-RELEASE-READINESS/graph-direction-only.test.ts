import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🧪️tests";
const fixture = JSON.parse(readFileSync(`${root}/direction.json`, "utf8"));
test("SQL independently names the source output and target input", () => {
  const db = new Database(":memory:");
  db.run("create table ports(node text, direction text, id text, label text);");
  const add = db.prepare("insert into ports values(?,?,?,?)");
  for (const n of fixture.nodes) for (const [direction, rows] of [["in", n.inputs], ["out", n.outputs]] as const) for (const p of rows as any[]) add.run(n.id, direction, p.id, p.label ?? null);
  const get = db.prepare(`select case when label is not null and length(label)>0 then label when id=direction and (select count(*) from ports p2 where p2.node=ports.node and p2.direction=ports.direction)=1 then ?4 else id end as name from ports where node=?1 and direction=?2 and id=?3`);
  for (const locale of ["en","de"]) {
    const labels = fixture[locale];
    const endpoint = (node: string, dir: string, id: string) => (get.get(node,dir,id,dir==="in"?labels.input:labels.output) as any).name;
    expect(`A · ${endpoint("a","out","out")} → B · ${endpoint("b","in","in")}`).toBe(labels.wire);
    expect(endpoint("c","in","in")).toBe("Input");
    expect(endpoint("d","in","in")).toBe("in");
    expect(endpoint("e","in","same")).toBe("input-name");
    expect(endpoint("e","out","same")).toBe("output-name");
  }
  db.close();
});

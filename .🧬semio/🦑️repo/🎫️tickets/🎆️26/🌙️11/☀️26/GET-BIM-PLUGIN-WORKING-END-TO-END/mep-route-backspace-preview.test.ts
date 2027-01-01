import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import vector from "./mep-route-backspace-preview.cases.json";

test("Backspace refreshes the same pointer against its new route anchor", () => {
 using db = new Database(":memory:");
 const point = db.query("select ?3 as x, ?2 as y, abs(atan2(?4 - ?2, ?3 - ?1)) < pi()/8 as horizontal");
 for (const [anchor, expected] of [[vector.second, vector.before], [vector.first, vector.after]]) {
  const row=point.get(...anchor!,...vector.pointer) as {x:number;y:number;horizontal:number};
  expect(row.horizontal).toBe(1);
  expect([row.x,row.y]).toEqual(expected);
 }
 const review=JSON.parse(readFileSync(new URL("./🗑️generated/mep-route-backspace-review.json", import.meta.url),"utf8"));
 const source=readFileSync(new URL("./🗑️generated/sheet-objects/"+review.changes[0].after, import.meta.url),"utf8");
 const back=source.split("GestureKey::Back => {")[1]!.split("}")[0]!;
 expect(back).toContain("self.vertices.pop()?");
 expect(back).toContain("self.snap(ctx, &pointer)");
});

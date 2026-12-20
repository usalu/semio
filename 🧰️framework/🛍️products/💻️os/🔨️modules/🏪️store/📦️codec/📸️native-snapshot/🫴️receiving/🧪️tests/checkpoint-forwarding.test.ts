/** ✅️ The boxed snapshot receiver retains its caller's validation checkpoint. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("boxed admission forwards the exact validation checkpoint", () => {
  const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const boxed = source.slice(source.indexOf("pub fn admit_box<"), source.indexOf("pub fn admit<S:", source.indexOf("pub fn admit_box<")));
  const call = boxed.match(/Self::admit\(([^)]*)\)/)?.[1]?.split(",").map(part => part.trim());
  using db = new Database(":memory:");
  expect(db.query("SELECT json_array_length(?) AS count, json_extract(?, '$[5]') AS checkpoint").get(JSON.stringify(call), JSON.stringify(call))).toEqual({ count: 6, checkpoint: "checkpoint" });
  expect(source).toContain("Self{receiver,checkpoint,position:0,complete:false}");
  expect(source).toContain("(self.checkpoint)(value,self.position)?");
});

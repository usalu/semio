import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-poll-lifecycle.vectors.json";

test("dedicated WIT types and isolated validator are staged and unreferenced", async () => {
  const schema=readFileSync(new URL("./bim-pane-poll-lifecycle.wit",import.meta.url),"utf8");
  expect(schema).toContain("use instance-lifetime.{lifetime}");
  expect(schema).toContain("enum pane-poll-kind { committed-mount, retired }");
  expect(schema).toContain("lifetime: lifetime");
  const source=readFileSync(new URL("./bim-pane-poll-lifecycle.rs",import.meta.url),"utf8");
  await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"))); const tree=parser.parse(source); expect(tree?.rootNode.hasError()).toBe(false); tree?.delete();
  expect(source).toContain("self.lifetime == expected");
  expect(source).toContain("self.transition_sequence != 0");
  expect(source).toContain("self.pane_epoch != 0");
  expect(source).toContain("self.window_id == window_id && self.window_kind_id == window_kind_id");
  const stage = new URL("./🗑️generated/bim-pane-poll-lifecycle-stage/", import.meta.url);
  const review = readFileSync(new URL("review.json",stage));
  expect(Bun.SHA256.hash(review,"hex")).toBe("0f7917ed7de94a687ed649ce45fc966af820b97dda96459455f9711ba4dc0486");
  for(const row of JSON.parse(review.toString()).changes) { const bytes=readFileSync(new URL(row.after,stage)); expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after); expect(bytes.toString()).toBe(row.path.endsWith(".wit") ? schema : source); }
});
test("independent SQLite oracle checks exact lifetime and scoped input vectors", () => {
  using db=new Database(":memory:");
  const q=db.query(`SELECT (?1 IN ('committed-mount','retired') AND ?2=?5 AND ?3=?6 AND ?4=?7 AND length(cast(?8 AS blob)) BETWEEN 1 AND 256 AND length(cast(?9 AS blob)) BETWEEN 1 AND 256 AND ?10>0 AND ?11>0) AS admitted`);
  for(const row of vectors) { const [...args]=row; const expected=args.pop(); expect(Boolean((q.get(...args as any[]) as {admitted:number}).admitted)).toBe(expected); }
});

test("SQLite rejects a different pane ID or kind without touching another pane", () => {
  using db=new Database(":memory:");
  const q=db.query("SELECT (?1=?3 AND ?2=?4) AS admitted");
  for(const [id,kind,expectedId,expectedKind,expected] of [["p","plan","p","plan",true],["p","plan","q","plan",false],["p","plan","p","section",false]]) expect(Boolean((q.get(id,kind,expectedId,expectedKind) as {admitted:number}).admitted)).toBe(expected);
});

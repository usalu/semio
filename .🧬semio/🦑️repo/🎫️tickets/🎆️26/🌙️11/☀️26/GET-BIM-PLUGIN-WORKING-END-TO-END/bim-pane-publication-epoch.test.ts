import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync,writeFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-publication-epoch.vectors.json";

type Vector = readonly [string, "mount" | "retire" | "begin" | "advance", number | null, boolean];
const stage = new URL("./🗑️generated/bim-pane-publication-epoch-stage/",import.meta.url);
const digest = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");

test("the staged guest registry captures and checks the pane epoch before each write",async () => {
  const review = readFileSync(new URL("review.json",stage));
  expect(digest(review)).toBe("5010f765661b6a71101c4a7bea719088737fbffe7ee8cf829840cfaf5edce922");
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const rows = JSON.parse(review.toString()).changes as { path: string; after: string }[];
  for (const row of rows) {
    const bytes = readFileSync(new URL(row.after,stage));
    const tree = parser.parse(bytes.toString());
    expect(digest(bytes)).toBe(row.after);
    expect(tree?.rootNode.hasError()).toBe(false);
    tree?.delete();
    if (row.path.endsWith("pane-epoch.rs")) {
      expect(bytes).toEqual(readFileSync(new URL("./bim-pane-publication-epoch.rs",import.meta.url)));
    } else {
      const source = bytes.toString();
      expect(source).toMatch(/pane_epoch:partition\.pane_epoch\.captured\(\)/);
      expect(source).toMatch(/pane_epoch: partition\.pane_epoch\.captured\(\)/);
      expect(source).toContain("Some(owner) if owner.admits_pane(&authority.window_id, authority.pane_epoch)");
      expect(source).toContain("if !self.admits_pane(&publication.window_id, publication.pane_epoch)");
      expect(source).toContain("window publication belongs to a retired pane");
    }
  }
});

test("independent SQLite oracle agrees with the neutral begin and advance vectors", () => {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE pane(name TEXT PRIMARY KEY,epoch INTEGER NOT NULL,retired INTEGER NOT NULL)");
  const mount = db.query(`INSERT INTO pane VALUES (?, ?, 0) ON CONFLICT(name) DO UPDATE SET epoch=excluded.epoch, retired=0
    WHERE (pane.retired=0 AND pane.epoch=excluded.epoch) OR (pane.retired=1 AND pane.epoch<excluded.epoch)`);
  const retire = db.query("UPDATE pane SET retired=1 WHERE name=? AND epoch=?");
  const write = db.query("SELECT CASE WHEN name IS NULL THEN ?2 IS NULL ELSE retired=0 AND epoch IS ?2 END AS admitted FROM (SELECT ?1 AS paneName) LEFT JOIN pane ON pane.name=paneName");
  for (const [pane,type,epoch,expected] of vectors as Vector[]) {
    const actual = type === "mount" ? mount.run(pane,epoch).changes === 1 :
      type === "retire" ? retire.run(pane,epoch).changes === 1 :
      Boolean((write.get(pane,epoch) as { admitted: number }).admitted);
    expect(actual,[pane,type,epoch].join(" ")).toBe(expected);
  }
  const lines = (vectors as Vector[]).map(([pane,type,epoch,expected]) => {
    const index = pane === "plan" ? 0 : 1;
    const number = epoch === null ? "None" : "NonZeroU64::new(" + epoch + ")";
    const epochArgument = type === "mount" || type === "retire" ? number + ".unwrap()" : number;
    const actual = type === "begin" || type === "advance" ? "admits" : type;
    return "    assert_eq!(panes[" + index + "]." + actual + "(" + epochArgument + "), " + expected + ");";
  });
  const source = readFileSync(new URL("./bim-pane-publication-epoch.rs",import.meta.url),"utf8");
  writeFileSync(new URL("native-epoch.rs",stage), `mod production {
${source}
}
use production::PaneEpoch;
use std::num::NonZeroU64;
#[test]
fn vectors() {
    let mut panes = [PaneEpoch::default(); 2];
${lines.join("\n")}
}
`);
});

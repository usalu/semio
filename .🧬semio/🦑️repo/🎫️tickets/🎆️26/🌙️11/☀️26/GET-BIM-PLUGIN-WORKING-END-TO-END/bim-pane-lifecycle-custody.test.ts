import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-lifecycle-ingress.vectors.json";
const stage = new URL("./🗑️generated/bim-pane-lifecycle-custody-stage/", import.meta.url);
const digest = (s: Uint8Array) => Bun.SHA256.hash(s,"hex");
test("staged host event consumes scoped typed lifecycle at the transient owner", async () => {
  const review = readFileSync(new URL("review.json",stage));
  expect(digest(review)).toBe("9b68ef3005d46460a9445adcd0d52a12cda93a6eb32dfc21c9cf498c5a7236e0");
  await Parser.init(); const parser = new Parser(); parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  for (const row of JSON.parse(review.toString()).changes) {
    const bytes=readFileSync(new URL(row.after,stage)); expect(digest(bytes)).toBe(row.after); const tree=parser.parse(bytes.toString()); expect(tree?.rootNode.hasError()).toBe(false); tree?.delete();
    if(row.path.endsWith("host-events/🦀️.rs")) { expect(row.before).toBe("62fd29476d9e3d5f8016cd3bd08a9f2e14cae88789e87738fc5c215a50c1ffe5"); expect(bytes.toString()).toContain("instance_operation_owner.retire_window(meta.instance_id, window_id)"); expect(bytes.toString()).toContain("window_transient_store.mount_pane"); expect(bytes.toString()).toContain("window_transient_store.retire_pane"); expect(bytes.toString()).toContain("PaneLifecycle::parse("); expect(bytes.toString()).toContain("if !pane_lifecycle::authenticated_worker_ingress() { return Err(invalid()); }"); expect(bytes.toString().indexOf("if !pane_lifecycle::authenticated_worker_ingress() { return Err(invalid()); }")).toBeLessThan(bytes.toString().indexOf("PaneLifecycle::parse(")); }
    if(row.path.endsWith("pane-lifecycle.rs")) { expect(bytes).toEqual(readFileSync(new URL("./bim-pane-lifecycle-ingress.rs",import.meta.url))); expect(bytes.toString()).toContain("const fn authenticated_worker_ingress() -> bool { false }"); }
  }
});
test("SQLite independently checks exact roster and canonical epochs", () => {
  using db=new Database(":memory:"); db.exec("CREATE TABLE roster(id TEXT, kind TEXT)");
  const insert=db.query("INSERT INTO roster VALUES (?,?)");
  const query=db.query("SELECT count(*) AS total, sum(kind = ?2) AS matching FROM roster WHERE id = ?1");
  for(const [kind,id,windowKind,epoch,selected,roster,expected] of vectors as [string,string,string,string,string,string[][],boolean][]) {
    db.exec("DELETE FROM roster"); for(const [i,k] of roster) insert.run(i,k);
    const row=query.get(id,windowKind) as {total:number,matching:number};
    const number=/^[1-9][0-9]*$/.test(epoch) && BigInt(epoch)<=18446744073709551615n;
    expect((kind==="committedMount" || kind==="retired") && !!id && !!windowKind && selected===id && number && row.total===1 && row.matching===1).toBe(expected);
  }
});

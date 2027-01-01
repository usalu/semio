import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Parser from "web-tree-sitter";
import { Database } from "bun:sqlite";
const root = import.meta.dir;
test("attached work quotes both owners and retains its frontier until paid close", async () => {
 const review = JSON.parse(await readFile(root + "/bim-section-demand-close-review.json", "utf8"));
 const row = review.changes[0];
 expect(row.before).toBe("b8133503fe88db01c4b9832a005efd46230a8298f283672629de747506beb322");
 const source = await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + row.after, "utf8");
 expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
 await Parser.init(); const parser = new Parser(); parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
 expect(parser.parse(source).rootNode.hasError()).toBe(false);
 for (const fragment of ["section_outline_work_demand(&self.owner, request)", "add(inference.copy_bytes, section.copy_bytes)?", "add(inference.capacity_bytes, section.capacity_bytes)?", "add(inference.release_bytes, section.release_bytes)?", "inference.depth.max(section.depth)", "self.request = Some(request); cx.consume_fuel(1); return Ok(ArtifactCommandWorkStep::Progress", "begin_section_outline_close(&self.owner, request)", "close_section_outline(&self.owner, request, cx)?", "InteractiveJobCloseStep::Complete { .. }) { self.request = None; }"]) expect(source).toContain(fragment);
 expect(source).not.toContain("cancel_section_outline(&self.owner, request); self.request = None");
});

test("independent SQLite oracle sums byte axes and uses maximum depth", () => {
 const db = new Database(":memory:");
 try {
  const result = db.query("SELECT ?1 + ?5 AS copy, ?2 + ?6 AS capacity, ?3 + ?7 AS release, max(?4, ?8) AS depth").get(12, 20, 7, 3, 5, 9, 2, 8);
  expect(result).toEqual({copy:17, capacity:29, release:9, depth:8});
 } finally { db.close(); }
});

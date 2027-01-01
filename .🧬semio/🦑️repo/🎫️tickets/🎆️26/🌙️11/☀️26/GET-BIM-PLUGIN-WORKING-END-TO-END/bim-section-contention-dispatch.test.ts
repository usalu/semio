import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Parser from "web-tree-sitter";
const root = import.meta.dir;
test("exact consumer retains addressed retry semantics", async () => {
 const review = JSON.parse(await readFile(root + "/bim-section-contention-dispatch-review.json", "utf8"));
 expect(review.changes[0].before).toBe("4ebe1ef289ef4515b721c7b3300ce7ca7a8a4eea4f20b2cb9c48fb9df82c295d");
 const source = await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + review.changes[0].after, "utf8");
 expect(Bun.SHA256.hash(source, "hex")).toBe(review.changes[0].after);
 await Parser.init(); const parser = new Parser(); parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
 expect(parser.parse(source).rootNode.hasError()).toBe(false);
 for (const fragment of ["SectionOutlineRender::Queued => { analyse_model::reask(operation.app_instance_id)", "SectionOutlineRender::Busy => { analyse_model::wake(operation.app_instance_id)", "SectionOutlineRender::Pending => None", "take_section_retry(doc.render_operation().app_instance_id)", "if retry { analyse_model::retry_section_dispatch(doc.render_operation().app_instance_id); }", "SectionOutlineClaim::Requested(request)"]) expect(source).toContain(fragment);
 expect(source).not.toContain("with_section_outline(instance");
});

test("dedicated Section budget and retryable attachment parse", async () => {
 const review = JSON.parse(await readFile(root + "/bim-section-contention-dispatch-review.json", "utf8"));
 await Parser.init(); const parser = new Parser(); parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
 const sources: string[] = [];
 for (const row of review.changes) { const source = await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + row.after, "utf8"); expect(Bun.SHA256.hash(source, "hex")).toBe(row.after); expect(parser.parse(source).rootNode.hasError()).toBe(false); sources.push(source); }
 const [play, job, contract, unit] = sources;
 expect(contract).toContain("BIM_BOUNDED_WORK_ITEMS, 1024, 262_144");
 expect(contract).toContain('if CLASS == 2 { &["prepareSectionOutline"] }');
 expect(play).toContain("BimCommandJobFactory::<2>::new");
 expect(job).toContain("SectionOutlineAttachment::Busy => return Ok(ArtifactCommandWorkStep::Pending");
 expect(job).toContain("else if !self.done { (self.retry)(self.instance_id); }");
 expect(unit).toContain("section.contract.max_work_units_per_step, 1024");
});

test("Section factory preserves the effective Sheet command body", async () => {
 const review = JSON.parse(await readFile(root + "/bim-section-contention-dispatch-review.json", "utf8"));
 const row = review.changes.find((row: {path:string}) => row.path.includes("io-and-retained-commands"));
 expect(row.before).toBe("656e2c8d3b19b10564683f59d08616f51790ac755b4e8b13afe3c831a58048a0");
 const before = await readFile(root + "/🗑️generated/sheet-objects/" + row.before, "utf8");
 const after = await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + row.after, "utf8");
 expect(Bun.SHA256.hash(before, "hex")).toBe(row.before);
 const body = (source: string) => source.slice(source.indexOf("pub(crate) fn bim_bounded_extent"), source.indexOf("const FILE_EXPORT_PUBLICATION"));
 expect(body(after)).toBe(body(before));
 expect(after).toContain('if CLASS == 1 { &["exportModel", "exportSheets"] }');
 expect(after).toContain('if CLASS == 1 { &FILE_EXPORT_PUBLICATION }');
});

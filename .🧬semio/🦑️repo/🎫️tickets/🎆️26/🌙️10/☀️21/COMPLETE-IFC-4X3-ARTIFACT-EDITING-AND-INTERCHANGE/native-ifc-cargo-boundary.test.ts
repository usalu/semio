import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const {readRustSourceClosureV1,rustSourceCountsV1} = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const root = resolve(".");
const subset = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const templates = subset + "/🧬️schema/🏷️templates";
const cfg = ["target_arch=wasm32","target_endian=little","target_env=p2","target_family=wasm","target_os=wasi","target_pointer_width=32","target_vendor=unknown"];
const read = async (path:string) => {
 try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
};
test("IFC4.3 native application and template planner fit the Cargo source limits independently", async () => {
 const [editor,domain] = await Promise.all([subset+"/📦️packages/🦀️rust/🦀️.rs",templates+"/🦀️.rs"].map(path=>readRustSourceClosureV1([resolve(path)],root,cfg,read)));
 for (const graph of [editor,domain]) {
  const {files,bytes,lines} = rustSourceCountsV1(graph);
  expect(files).toBeLessThanOrEqual(32);
  expect(bytes).toBeLessThanOrEqual(262144);
  expect(lines).toBeLessThanOrEqual(4000);
 }
 const names = (graph:readonly {path:string}[]) => graph.map(input=>input.path.replaceAll("\\","/"));
 expect(names(editor)).toContainEqual(expect.stringContaining("/✏️editor/render-work.rs"));
 expect(names(editor)).toContainEqual(expect.stringContaining("/✍️apply/work.rs"));
 expect(names(editor).some(path=>path.endsWith("/✍️apply/plan.rs"))).toBe(false);
 expect(names(domain)).toContainEqual(expect.stringContaining("/✍️apply/plan.rs"));
 expect(names(domain).some(path=>path.endsWith("/✍️apply/work.rs"))).toBe(false);
});

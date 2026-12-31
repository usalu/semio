import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const read = (p: string) => readFile(plugin + "/" + p, "utf8");
test("render projections bind both preview lanes to live child generation", async () => {
 const law = JSON.parse(await readFile(new URL("./🧫️render-child-generation.json", import.meta.url), "utf8"));
 expect(new Ajv().validate({type:"object",required:["cases","projections"],properties:{cases:{type:"array",minItems:5,items:{type:"object",required:["captured","current","restarting","visible"]}},projections:{type:"array",minItems:3,items:{type:"string"}}}},law)).toBe(true);
 const source = await read("🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs");
 const compact = (s: string) => s.replace(/\s+/g, "");
 for (const [index, name] of law.projections.entries()) {
  const start = source.indexOf("pub async fn " + name), end = source.indexOf("pub async fn ",start+1);
  expect(start).toBeGreaterThanOrEqual(0);
  const body = compact(source.slice(start,end<0?undefined:end));
  for (const call of ["render_snapshot_or(tool_runs, tool_machines.overlay_or(snapshot), child_composition.child_content_generation)","original_view_for(view_state.window_id.as_deref(), child_composition.child_content_generation)"]) {
   expect(body).toContain(compact(call));
   expect(body.replace(compact(call), "missing")).not.toContain(compact(call));
  }
 }
 const entry = compact(await read("⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs"));
 const ledger = compact(await read("⏯️tool-run/📒️driver-and-ledger/🦀️.rs"));
 const history = compact(await read("⏪️time-travel/📒️time-travel-ledger/🦀️.rs"));
 expect(entry).toContain(compact("!self.restarting_child_inputs && self.child_inputs.is_none_or(|(captured, _)| captured == generation)"));
 expect(ledger).toContain(compact("if !entry.child_inputs_current(child_generation) { return None; }"));
 expect(history).toContain(compact("tool_runs.overlay_or(committed, child_generation)"));
 const db = new Database(":memory:");
 const query = db.query("SELECT NOT ?1 AND (?2 IS NULL OR ?2 = ?3) AS visible");
 for (const row of law.cases) expect(Boolean((query.get(row.restarting ? 1 : 0,row.captured,row.current) as {visible:number}).visible)).toBe(row.visible);
 db.close();
});

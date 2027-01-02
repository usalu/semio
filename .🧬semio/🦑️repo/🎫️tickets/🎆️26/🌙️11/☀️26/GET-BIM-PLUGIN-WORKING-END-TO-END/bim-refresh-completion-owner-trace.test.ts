import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
const reactor = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/";
test("original command owns refresh but its borrow is only turn-local", () => {
 const manifest = readFileSync(reactor + "🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs", "utf8");
 const exchange = readFileSync(reactor + "🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs", "utf8");
 const wire = readFileSync(reactor + "🏃️runtime/📦️instances/🖼️wire-frames/🦀️.rs", "utf8");
 const runtime = readFileSync(reactor + "🏃️runtime/📥️staging/♻️reactor-lifecycle/🗃️instance-registry/🦀️.rs", "utf8");
 const surfaces = readFileSync(reactor + "🪟️surfaces/🦀️.rs", "utf8");
 expect(manifest).toContain("refresh:ManuallyDrop<Option<Box<OriginalSurfaceRefresh>>>");
 expect(manifest).toContain("refresh.advance(&mut instance.surface_contexts, &mut meta.view_state, cx)");
 expect(exchange).toContain("owner.advance_manifest_step(runtime,instance_id");
 expect(wire).toContain("runtime.instances.try_borrow_mut()");
 expect(runtime).toContain("pub fn live_instance_key(&self,instance:u32)");
 expect(runtime).toContain("filter(|slot|slot.cell.is_live())");
 expect(surfaces).toContain("    version:u64,");
 expect(surfaces).not.toContain("pub version:u64");
});

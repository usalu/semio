// 🔎️ Verify the sparse source overlay and the isolated shared lookup change.
import { strict as assert } from "node:assert";
import { dirname, join } from "node:path";
const root = dirname(import.meta.path), generated = join(root, "🗑️generated");
const stage = join(generated, "house-generic-opening-source-overlay");
const base = join(generated, "house-bcf-first-opening-void");
const sha = (v: string | ArrayBuffer) => new Bun.CryptoHasher("sha256").update(v).digest("hex");
const manifestText = await Bun.file(join(stage, "overlay.json")).text();
assert.equal(sha(manifestText), "1a9f108d84538ab56bf64f86f4ba2c7b6a222bd400a6765bad1895ccde77daf1");
const manifest = JSON.parse(manifestText);
assert.equal(sha(await Bun.file(join(base, "inventory.json")).arrayBuffer()), manifest.inventory);
assert.equal(manifest.files.length, 4);
for (const file of manifest.files) {
  assert.ok(file.path.includes("/🪟️opening-frames/"));
  const body = await Bun.file(join(stage,"tree",file.path)).arrayBuffer();
  assert.equal(sha(body),file.sha256);
  if (file.base) assert.equal(sha(await Bun.file(join(base,"tree",file.path)).arrayBuffer()),file.base);
}
const find = (fragment: string) => manifest.files.find((f: {path:string}) => f.path.includes(fragment)).path;
const module = await Bun.file(join(stage,"tree",find("🔎️ifc-type"))).text();
assert.ok(module.includes("pub(super) fn step_window_type("));
assert.ok(module.includes("OpeningKind::Void { .. } => return Ok(true)"));
assert.ok(module.includes("cx.charge_retained_item"));
for (const [part, prior] of [["🪟️ifc-straight","ifc-straight-window-void-source.rs"],["🌀️ifc-curved","ifc-curved-window-source.rs"]]) {
  const after = await Bun.file(join(stage,"tree",find(part))).text();
  const before = await Bun.file(join(generated,prior)).text();
  const start = "        if self.phase == 2 {\n";
  const end = "        if self.phase != 3";
  const normalize = (s: string) => {
    const a=s.indexOf(start), b=s.indexOf(end,a);
    assert.ok(a>=0 && b>a);
    return (s.slice(0,a)+s.slice(b)).replace("use super::ifc_type::step_window_type;\n","");
  };
  assert.equal(normalize(after),normalize(before));
  assert.ok(after.includes("step_window_type(model, opening, &mut self.type_index, &mut self.byte, cx)"));
}
console.log("Pinned base and four-file overlay verified; both proofs differ only at shared lookup.");

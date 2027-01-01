import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020.js";
const root = import.meta.dir;
const review = JSON.parse(await readFile(root + "/bim-section-cold-dispatch-review.json", "utf8"));
const parent = JSON.parse(await readFile(root + "/🗑️generated/section-warm-provenance-exact.json", "utf8"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const object = async (suffix: string) => { const row = review.changes.find((row: {path:string}) => row.path.endsWith(suffix)); if (!row) throw Error(suffix); const bytes = await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + row.after); expect(sha(bytes)).toBe(row.after); return bytes.toString(); };
test("review follows the exact parent and pins all output", async () => {
  for (const row of review.changes) {
    const parentRow = parent.changes.find((item: {path:string}) => item.path === row.path);
    if (row.path.endsWith("✏️editor/📋️manifest/🦀️.rs")) {
      expect(row.before).toBe("23d714724724288ac1e9fdd4881650aba958194f4ea02ab664549e510120c51d");
      expect(sha(await readFile(root + "/🗑️generated/am/01/objects/" + row.before))).toBe(row.before);
    } else expect(row.before).toBe(parentRow?.after ?? null);
    expect(sha(await readFile(root + "/🗑️generated/section-cold-dispatch-objects/" + row.after))).toBe(row.after);
  }
});
test("neutral action tokens are lossless canonical u64 values", async () => {
  const schema = JSON.parse(await object("🌳️prepare-outline/🧬️schema/🔣️.json"));
  const vectors = JSON.parse(await object("🌳️prepare-outline/🧪️tests/🔣️.json"));
  const valid = new Ajv2020().compile(schema);
  for (const row of vectors.cases) {
    const value = { window: row.window, generation: row.generation, ...(row.windowId ? { windowId: row.windowId } : {}) };
    const accepted = Boolean(valid(value)) && BigInt(row.generation) <= 18446744073709551615n;
    expect(accepted).toBe(row.valid);
  }
});
test("dispatch and job bind window, generation and revision", async () => {
  const app = await object("🖥️play-app/🦀️.rs");
  const job = await object("🖇️underlays/🪟️windows/🦀️.rs");
  const bridge = await object("🔀️args-bridge/🦀️.rs");
  const core = await object("✏️editor/🦀️.rs");
  const manifest = await object("✏️editor/📋️manifest/🦀️.rs");
  expect(manifest).toContain("in_palette: !pointer && action.in_palette");
  expect(core).toContain('if $id == "prepareSectionOutline" { action.chrome() }');
  expect(app).toContain('action: "prepareSectionOutline"');
  expect(app).toContain("request.generation().to_string()");
  expect(bridge).toContain('&["window", "generation"]');
  for (const needle of ["attach_section_outline(&owner, window, generation)", "canonical_base_revision != request.revision", "rendered_revision_ready", "Analysis::read_rendered", "SectionOutlineAdvance::Published", "section_outline_redraw()", "cancel_section_outline(&self.owner, &request)"]) expect(job).toContain(needle);
});

import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
const root = import.meta.dir;
const review = JSON.parse(await readFile(root + "/bim-section-combined-review.json", "utf8"));
const release = JSON.parse(await readFile(root + "/bim-plan-outline-release-review.json", "utf8"));
const stage = JSON.parse(await readFile(root + "/🗑️generated/am/01/stage.json", "utf8"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const find = (suffix: string) => { const row = review.changes.find((row: {path:string}) => row.path.endsWith(suffix)); if (!row) throw Error(suffix); return row; };
const contents = async (suffix: string) => { const row = find(suffix); const bytes = await readFile(root + "/🗑️generated/section-merged-objects/" + row.after); expect(sha(bytes)).toBe(row.after); return bytes.toString(); };
test("each combined object follows the exact 39-row release or frozen stage", async () => {
  for (const row of review.changes) {
    const prior = release.changes.find((change: {path:string}) => change.path === row.path)?.after ?? stage.objects[row.path] ?? null;
    expect(row.before).toBe(prior);
    const bytes = await readFile(root + "/🗑️generated/section-merged-objects/" + row.after);
    expect(sha(bytes)).toBe(row.after);
  }
});
test("retained candidates and targeted highlights coexist", async () => {
  const pick = await contents("📐️section/🎯️pick/🦀️.rs");
  const section = await contents("📐️section/🦀️.rs");
  const unit = await contents("📐️section/🎯️pick/🧪️tests/🔬️unit/🦀️.rs");
  for (const needle of ["pub struct RetainedSectionPicks", "pub fn element_id_after", "pub fn unlined_for", "fn target_rows", "semio_framework_value::RetireOwned"]) expect(pick).toContain(needle);
  for (const needle of ["pub fn from_index", "pub fn from_pick", "pub fn render_pages_with_outline", "pub fn render_over_with_outline", "pick::unlined_for"]) expect(section).toContain(needle);
  for (const needle of ["candidate_ids_are_the_retained_visible_pick_shapes", "synthetic_room_and_opening_rectangles_follow_the_crop", "retained_section"]) expect(unit).toContain(needle);
  expect(unit).not.toContain("<<<<<<<");
});

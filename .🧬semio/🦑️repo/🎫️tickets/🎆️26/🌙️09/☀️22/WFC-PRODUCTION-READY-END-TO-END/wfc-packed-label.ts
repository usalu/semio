import assert from "node:assert/strict";

export const WFC_PACKED_DESCRIPTOR_V1 = "🔌️plugin-modules/🀄️wfc/🔣️.json";
/** 📁 Selects the publication owner's active release or its unversioned assets. */
export function packedDescriptorPathV1(release?: string): string {
  if (release === undefined) return WFC_PACKED_DESCRIPTOR_V1;
  assert.match(release, /^[0-9a-f]{12}$/u, "Invalid publication release");
  return `r/${release}/${WFC_PACKED_DESCRIPTOR_V1}`;
}
type Pair = { en: string; de: string };
type Row = Record<string, any>;
const kinds: Record<string, string> = { bitmap: "s.wfc.bitmap", grid2d: "s.wfc.grid2d", wfc2d: "s.wfc.wfc2d", grid3d: "s.wfc.grid3d", wfc3d: "s.wfc.wfc3d" };
function pair(value: unknown): Pair {
  assert.ok(value && typeof value === "object", "Missing native labels");
  const row = value as Row;
  assert.ok(typeof row.en === "string" && row.en.trim() && typeof row.de === "string" && row.de.trim(), "Both native labels are required");
  return { en: row.en, de: row.de };
}
function one(rows: unknown, match: (row: Row) => boolean, name: string): Row {
  assert.ok(Array.isArray(rows), name + " list required");
  const selected = rows.filter(row => row && typeof row === "object" && match(row));
  assert.equal(selected.length, 1, name + " must resolve uniquely");
  return selected[0];
}
/** 🏷️ Resolves candidate-authored labels using the complete dialect and editor identity. */
export function packedLabelsV1(value: unknown, variant: string, exampleId: string): { example: Pair; fill: Pair } {
  assert.ok(Object.hasOwn(kinds, variant), "Unknown WFC editor: " + variant);
  assert.ok(value && typeof value === "object", "Packed component descriptor required");
  const manifest = (value as Row).manifest;
  assert.ok(manifest && typeof manifest === "object", "Packed component manifest required");
  const kind = kinds[variant], standard = "1", subset = "*";
  const example = one(manifest.examples, row => row.id === exampleId && row.dialect?.artifactKind === kind && row.dialect?.standard === standard && row.dialect?.subset === subset, "Example " + variant + "/" + exampleId);
  const app = one(manifest.apps, row => row.id === `${kind}@${standard}/${subset}#editor`, "Editor " + variant);
  const fill = one(app.tools, row => row.id === "fill", "Fill tool " + variant);
  return { example: pair(example.label?.native), fill: pair(fill.label?.native) };
}

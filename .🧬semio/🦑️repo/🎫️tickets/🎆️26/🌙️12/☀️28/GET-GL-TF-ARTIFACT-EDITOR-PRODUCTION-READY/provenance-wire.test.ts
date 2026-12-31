import { expect, test } from "bun:test";
const root = process.cwd() + "/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const { parseGltfSnapshot } = await import(root + "/🧬️schema/📸️snapshot/🟦️.ts");
const { parseGltfDiff } = await import(root + "/🧬️schema/🔺️diff/🟦️.ts");
const { parseGltfMutation } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");
const fixture = await Bun.file(root + "/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌱️minimal/🔣️.json").json();
test("provenance defaults false and survives JSON and event parsing", () => {
  expect(parseGltfSnapshot(fixture).omittedOpaqueGlbChunks).toBe(false);
  for (const value of [false, true]) {
    expect(parseGltfSnapshot({ ...fixture, omittedOpaqueGlbChunks: value }).omittedOpaqueGlbChunks).toBe(value);
    expect(parseGltfDiff({ omittedOpaqueGlbChunks: value }).omittedOpaqueGlbChunks).toBe(value);
    expect(parseGltfMutation({ mutation: "changeOmittedOpaqueGlbChunks", payload: { phase: "apply", value: { value } } })).toEqual({ mutation: "changeOmittedOpaqueGlbChunks", payload: { phase: "apply", value: { value } } });
  }
});

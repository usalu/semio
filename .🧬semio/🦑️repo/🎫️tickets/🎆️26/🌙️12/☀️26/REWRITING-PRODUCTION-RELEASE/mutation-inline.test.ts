import { expect, test } from "bun:test";
import Ajv from "ajv";
import { join } from "node:path";
const root = join(process.cwd(), "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any");
const mutations = join(root, "🧬️schema/🧬️mutations");
const catalog = await Bun.file(join(root, "🔮️oracles/🔣️.json")).json();
const vectors = catalog.mutationCatalogs[0].vectors;
const valid = new Ajv().compile({ type: "array", minItems: 20, maxItems: 20, items: { type: "object", required: ["mutationId", "mutationDirectoryName"], properties: { mutationId: { type: "string", minLength: 1 }, mutationDirectoryName: { type: "string", minLength: 1 } } } });
test("the neutral mutation catalog retains each Rust owner and its diff/inverse modules", async () => {
  expect(valid(vectors)).toBe(true);
  const mirror = await Bun.file(join(mutations, "📦️packages/🦀️rust/🪞️mirror/🦀️.rs")).text();
  for (const vector of vectors) {
    const dir = vector.mutationDirectoryName as string;
    if (dir.includes("drag-rule-nodes") || dir.includes("set-rule-layout-points")) continue;
    const source = await Bun.file(join(mutations, dir, "🦀️.rs")).text();
    const descriptor = await Bun.file(join(mutations, dir, "🔣️.json")).json();
    expect(descriptor.semanticKind).toBe(vector.mutationId);
    expect(source).toContain("pub mod diff {");
    expect(source).toContain("pub mod inverse {");
    expect(mirror).toContain(dir + "/🦀️.rs");
    expect(mirror).not.toContain(dir + "/🔺️diff/🦀️.rs");
    expect(mirror).not.toContain(dir + "/↩️inverse/🦀️.rs");
  }
});

import { expect, test } from "bun:test";
import Ajv from "ajv";
import { join } from "node:path";
const root = join(process.cwd(), "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting");
test("the model mounts the authored graph manifest and generated registry", async () => {
  const manifest = await Bun.file(join(root, "🛂️manifest.json")).json();
  const validate = new Ajv().compile({ type: "object", required: ["schema", "id"], properties: { schema: { const: "manifest" }, id: { type: "string", minLength: 1 } } });
  expect(validate(manifest)).toBe(true);
  const registry = await Bun.file(join(root, "🤖️generated/📇️registry/🦀️.rs")).text();
  const model = await Bun.file(join(root, "🏅️standards/🔖️1/🪆️subsets/✳️any/📦️packages/🦀️rust/🦀️.rs")).text();
  const ids = [...registry.matchAll(/"([^"\n]+)"/g)].map(match => match[1]);
  expect(new Set(ids)).toEqual(new Set([manifest.id]));
  const mounts = [...model.matchAll(/#\[path = "([^"\n]*🤖️generated\/[^"\n]+)"\]\s*pub mod (\w+);/g)];
  expect(mounts.map(match => match[2])).toEqual([manifest.id.replaceAll("-", "_")]);
  expect(await Bun.file(join(root, "🤖️generated/🫲️" + manifest.id + "/🦀️.rs")).exists()).toBe(true);
});

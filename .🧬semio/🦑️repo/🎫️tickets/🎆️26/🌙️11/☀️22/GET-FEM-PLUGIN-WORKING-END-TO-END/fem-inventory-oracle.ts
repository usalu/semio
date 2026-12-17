import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import Ajv, { type AnySchema } from "ajv";

const root = resolve(import.meta.dir, "../../../../../../..");
const artifacts = join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts");
const subset = "🏅️standards/🔖️1/🪆️subsets/🌐️any";
const transient = "✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient";
const artifact2d = join(artifacts, "◻️2d", subset);
const transientRoot = join(artifact2d, transient);
const parse = async (path: string) => JSON.parse(await readFile(path, "utf8"));

const schema = await parse(join(transientRoot, "🧬️schema/🔣️.json")) as AnySchema;
const validate = new Ajv({ strict: false }).compile(schema);
const partition = await parse(join(transientRoot, "🧪️tests/🧫️fixtures/🧫️clock/🔣️.json"));
const observed = new Map<string, unknown>();
for (const { windowId, clock } of partition.steps) {
  assert.ok(validate({ clock }), JSON.stringify(validate.errors));
  observed.set(windowId, clock);
}
assert.deepEqual(Object.fromEntries(observed), partition.expected);
const codec = await parse(join(transientRoot, "🧪️tests/🧫️fixtures/🧫️codec/🔣️.json"));
for (const { before, after } of codec.cases) {
  assert.ok(validate(before), JSON.stringify(validate.errors));
  assert.ok(validate(after), JSON.stringify(validate.errors));
}
assert.equal(validate({ clock: { phase: 1.01, playing: true, reverse: false } }), false);
assert.equal(validate({ clock: { phase: 0.5, reverse: false } }), false);
console.log(`Playback clock: ${partition.steps.length} partition steps and ${codec.cases.length} codec fixtures match JSON Schema`);

const bridge = process.argv[2];
if (bridge) {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const coordinates = [
    { artifact: "s.fem.2d", owner: artifact2d, surface: undefined },
    { artifact: "s.fem.3d", owner: join(artifacts, "🧊️3d", subset), surface: undefined },
    { artifact: "s.fem.2d", owner: transientRoot, surface: transient },
  ];
  for (const { artifact, owner, surface } of coordinates) {
    const output = Bun.spawnSync([resolve(bridge), "list-mutations", artifact, "1", "any", ...(surface ? [surface] : [])], { cwd: root });
    assert.equal(output.exitCode, 0, output.stderr.toString());
    const inventory = JSON.parse(output.stdout.toString());
    assert.equal(inventory.schema, "semio.repository-test.runtime-inventory/v2");
    assert.equal(inventory.artifact, artifact);
    assert.equal(inventory.standard, "1");
    assert.equal(inventory.subset, "any");
    assert.equal(inventory.surface, surface);
    const mutations = await parse(join(owner, "🧬️schema/🧬️mutations/🔣️.json"));
    const expected = mutations.oneOf.map((choice: { $ref?: string; properties?: Record<string, { $ref: string }> }) => {
      const reference = choice.$ref ?? Object.values(choice.properties ?? {})[0]?.$ref;
      assert.ok(reference, `Missing mutation schema reference for ${artifact}`);
      return reference.split("/").at(-2);
    });
    const ids = inventory.mutations.map(({ id }: { id: string }) => id);
    assert.ok(ids.length > 0);
    assert.equal(new Set(ids).size, ids.length);
    assert.deepEqual(ids.sort(), expected.sort(), [artifact, surface].filter(Boolean).join(" "));
    await writeFile(join(generated, `bridge-${artifact}${surface ? "-transient" : ""}.json`), output.stdout);
    console.log(`${artifact}${surface ? " results transient" : ""}: ${ids.length} mutations match JSON Schema`);
  }
}

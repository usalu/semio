import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join } from "node:path";

const descriptorNames = ["🛂️.descriptor.semio", "🔣️.json"];
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");

export async function componentFileSha256(path) {
  const hash = createHash("sha256");
  for await (const chunk of Bun.file(path).stream()) hash.update(chunk);
  return hash.digest("hex");
}

export async function exactComponentInput(component, descriptorDirectory) {
  const [componentSha, pack, json] = await Promise.all([
    componentFileSha256(component),
    ...descriptorNames.map(name => Bun.file(join(descriptorDirectory, name)).bytes()),
  ]);
  return { identity: { component: componentSha, pack: sha256(pack), json: sha256(json) }, pack, json };
}

export function verifyExactComponentInput(emitted, observed) {
  assert.equal(observed.component, emitted.component, "Descriptor proof identifies a different component");
  assert.equal(observed.pack, emitted.pack, "Descriptor Pack differs from the emitted Pack");
  assert.equal(observed.json, emitted.json, "Descriptor JSON differs from the emitted JSON");
}

export async function readVerifiedComponentInput(component, descriptorDirectory) {
  const expected = await Bun.file(join(descriptorDirectory, "component-input.json")).json();
  const emitted = await exactComponentInput(component, descriptorDirectory);
  verifyExactComponentInput(expected, emitted.identity);
  return emitted;
}

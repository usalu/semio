import assert from "node:assert/strict";
import { getNodeValue, parseTree, type Node, type ParseError } from "jsonc-parser";
import Ajv from "ajv";
import { validateBytes } from "gltf-validator";

const fixture = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧵️source-form-and-json/🧪️tests/native-json.json").json();
const errors: ParseError[] = [];
const tree = parseTree(fixture.wire, errors, { disallowComments: true });
assert.deepEqual(errors, []);
assert.ok(tree);
const keys = (node: Node) => node.children?.map(property => property.children?.[0]?.value);
assert.deepEqual(keys(tree), fixture.orderedKeys[0]);
const values = tree.children?.[1]?.children?.[1];
assert.ok(values);
const nested = values.children?.[3];
assert.ok(nested);
assert.deepEqual(keys(nested), fixture.orderedKeys[1]);
assert.equal(JSON.stringify(getNodeValue(tree)), JSON.stringify({
  z: null,
  a: [true, fixture.scalar, fixture.text, { second: false, first: 0 }],
}));
console.log("An independent JSON tree reader preserved glTF extension member order and explicit null.");

const schema = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🔣️.json").json();
const scalars = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧪️tests/🔬️unit/🧫️native-wire-scalars.json").json();
const ajv = new Ajv({ strict: false }).addSchema(schema);
for (const [type, valid, invalid] of [
  ["GltfComponentType", scalars.componentCodes, scalars.invalidComponentCodes],
  ["GltfAccessorType", scalars.accessorKinds, scalars.invalidAccessorKinds],
  ["GltfAlphaMode", scalars.alphaModes, scalars.invalidAlphaModes],
  ["GltfAnimationPath", scalars.animationPaths, scalars.invalidAnimationPaths],
  ["GltfInterpolation", scalars.interpolations, scalars.invalidInterpolations],
]) {
  const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/${type}` });
  for (const value of valid) assert.ok(validate(value), `${type} refused ${value}`);
  for (const value of invalid) assert.ok(!validate(value), `${type} accepted ${value}`);
}
console.log("An independent schema validator matched the native glTF scalar fixtures.");

const cameraBytes = new Uint8Array(await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/camera-package.gltf").arrayBuffer());
const cameraReport = await validateBytes(cameraBytes, { format: "gltf" });
assert.equal(cameraReport.issues.numErrors, 0, JSON.stringify(cameraReport.issues.messages));
const cameraDocument = JSON.parse(new TextDecoder().decode(cameraBytes));
assert.equal(cameraDocument.cameras[0].extras, null);
assert.equal(cameraDocument.cameras[0].perspective.extras, null);
assert.deepEqual(Object.keys(cameraDocument.cameras[1].extras), ["z", "a"]);
console.log("Khronos accepted the camera fixture with explicit null and ordered metadata.");

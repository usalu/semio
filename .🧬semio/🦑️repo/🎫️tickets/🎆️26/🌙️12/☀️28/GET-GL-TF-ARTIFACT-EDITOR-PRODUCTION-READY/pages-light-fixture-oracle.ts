import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { KHRLightsPunctual, KHRMaterialsUnlit, KHRTextureTransform } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import { Vector3 } from "three";
import responsiveLaw from "./pages-responsive-law.json" with { type: "json" };

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/material-light.gltf";
const fixture = await Bun.file(path).json();
const light = fixture.extensions.KHR_lights_punctual.lights[0];
assert.equal(light.intensity, 12);
const io = new NodeIO().registerExtensions([KHRLightsPunctual, KHRMaterialsUnlit, KHRTextureTransform]);
for (const intensity of [0, 12, 120]) {
  light.intensity = intensity;
  const report = await validateBytes(Buffer.from(JSON.stringify(fixture)), { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const { json, resources } = await io.writeJSON(await io.readJSON({ json: fixture, resources: {} }));
  const description = json.extensions?.KHR_lights_punctual as typeof fixture.extensions.KHR_lights_punctual;
  assert.equal(description.lights[0].intensity, intensity);
  assert.equal(description.lights[0].range, 10);
  const scene = await io.readJSON({ json, resources });
  const control = scene.getRoot().listMaterials().find(material => material.getName() === "UnlitMask")!;
  assert.ok(control.getExtension("KHR_materials_unlit"));
  assert.ok(control.getBaseColorTextureInfo()?.getExtension("KHR_texture_transform"));
  const emitter = scene.getRoot().listNodes().find(node => node.getName() === "SpotNode")!;
  const lit = scene.getRoot().listNodes().find(node => node.getName() === "Lit")!;
  const target = new Vector3(...lit.getWorldTranslation()).add(new Vector3(0, -0.13, 0));
  const ray = target.sub(new Vector3(...emitter.getWorldTranslation()));
  assert.ok(ray.length() < light.range && ray.angleTo(new Vector3(0, 0, -1)) < light.spot.outerConeAngle);
}
console.log("Khronos Validator, glTF Transform and Three.js agree on three spotlight states and the lit triangle's position");

const responsiveDocument = await io.readJSON({ json: fixture, resources: {} });
const { name, interactionId, initialX, updatedX } = responsiveLaw.edit;
assert.equal(`node-${fixture.nodes.findIndex((node: { name: string }) => node.name === name)}`, interactionId);
const edited = responsiveDocument.getRoot().listNodes().find(node => node.getName() === name)!;
const [, y, z] = edited.getTranslation();
assert.equal(edited.getWorldTranslation()[0], initialX);
edited.setTranslation([updatedX, y, z]);
const glb = await io.writeBinary(responsiveDocument);
const report = await validateBytes(glb, { format: "glb" });
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
const roundTrip = await io.readBinary(glb);
assert.equal(roundTrip.getRoot().listNodes().find(node => node.getName() === name)?.getWorldTranslation()[0], updatedX);
console.log("glTF Transform round-tripped the responsive fixture tablet edit losslessly");

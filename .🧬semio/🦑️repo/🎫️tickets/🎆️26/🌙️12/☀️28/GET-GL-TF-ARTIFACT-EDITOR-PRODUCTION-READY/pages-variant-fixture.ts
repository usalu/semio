import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Document, NodeIO } from "@gltf-transform/core";
import { KHRMaterialsUnlit, KHRMaterialsVariants, type MappingList } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";

const relativeFixture = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🌲️panels/🧪️tests/variant-pages.json";

export async function makeVariantFixture() {
  const fixture = await Bun.file(resolve(relativeFixture)).json() as {
    count: number;
    shared: string;
    long: string;
    repeat: number;
    pages: { page: number; selected: number | null; options: number; first: string; last: string }[];
  };
  const names = Array.from({ length: fixture.count }, (_, at) =>
    at === 0 || at === 31 ? fixture.shared : at === 64 ? fixture.long.repeat(fixture.repeat) : `Finish ${at}`);
  const doc = new Document();
  const io = new NodeIO().registerExtensions([KHRMaterialsVariants, KHRMaterialsUnlit]);
  const extension = doc.createExtension(KHRMaterialsVariants);
  const variants = names.map(name => extension.createVariant(name));
  const unlit = doc.createExtension(KHRMaterialsUnlit);
  const pigment = (name: string, color: [number, number, number, number]) =>
    doc.createMaterial(name).setBaseColorFactor(color).setDoubleSided(true).setExtension("KHR_materials_unlit", unlit.createUnlit());
  const base = pigment("Default green", [0.05, 0.9, 0.08, 1]);
  const red = pigment("Selected red", [0.92, 0.03, 0.02, 1]);
  const mapping = extension.createMappingList()
    .addMapping(extension.createMapping().setMaterial(red).addVariant(variants[31]!).addVariant(variants[64]!));
  const buffer = doc.createBuffer();
  const positions = doc.createAccessor().setBuffer(buffer).setType("VEC3")
    .setArray(Float32Array.from([-1, -0.75, 0, 1, -0.75, 0, 0.1, 0.9, 0]));
  const primitive = doc.createPrimitive().setAttribute("POSITION", positions).setMaterial(base);
  primitive.setExtension("KHR_materials_variants", mapping);
  const mesh = doc.createMesh().addPrimitive(primitive);
  const title = "Material variant marker";
  const scene = doc.createScene().addChild(doc.createNode(title).setMesh(mesh));
  doc.getRoot().setDefaultScene(scene);
  const bytes = await io.writeBinary(doc);
  const report = await validateBytes(bytes, { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const decoded = await io.readBinary(bytes);
  const decodedExtension = decoded.getRoot().listExtensionsUsed().find(item => item instanceof KHRMaterialsVariants);
  assert.deepEqual(decodedExtension?.listVariants().map(variant => variant.getName()), names);
  const decodedPrimitive = decoded.getRoot().listMeshes()[0]?.listPrimitives()[0];
  assert.equal(decodedPrimitive?.getMaterial()?.getName(), "Default green");
  const remap = decodedPrimitive?.getExtension<MappingList>("KHR_materials_variants")?.listMappings()[0];
  assert.equal(remap?.getMaterial()?.getName(), "Selected red");
  assert.deepEqual(remap?.listVariants().map(variant => decodedExtension?.listVariants().indexOf(variant)), [31, 64]);
  return { bytes, title, names, pages: fixture.pages };
}

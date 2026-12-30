import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { PNG } from "pngjs";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { NodeIO } from "@gltf-transform/core";
import { KHRTextureTransform } from "@gltf-transform/extensions";

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🧪️tests/🧫️fixtures/📸️snapshot/🎨️material-textures/texture-instances-uv1.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
const schema = JSON.parse(readFileSync(path.replace(".json", ".schema.json"), "utf8"));
assert.equal(new Ajv({ strict: true }).validate(schema, fixture), true);
const { document, expected } = fixture;
assert.equal(document.images.length, expected.imageCount);
assert.deepEqual(document.textures.map((texture: { source: number }) => texture.source), expected.textureSources);
assert.equal(document.materials[0].emissiveTexture.texCoord, 0);
const image = PNG.sync.read(Buffer.from(document.images[0].uri.split(",")[1], "base64"));
assert.deepEqual([image.width,image.height],[2,2]);
assert.deepEqual([...image.data],[255,0,0,255,0,255,0,255,0,0,255,255,255,255,255,255]);
const io = new NodeIO().registerExtensions([KHRTextureTransform]);
const loaded = await io.readJSON({json: document, resources: {}});
assert.equal(loaded.getRoot().listTextures().length, 1);
const primitive = loaded.getRoot().listMeshes()[0]!.listPrimitives()[0]!;
assert.deepEqual([...primitive.getAttribute("POSITION")!.getArray()!],expected.positions);
assert.deepEqual([...primitive.getAttribute("TEXCOORD_0")!.getArray()!],expected.uv0);
assert.deepEqual([...primitive.getAttribute("TEXCOORD_1")!.getArray()!],expected.uv1);
const material = loaded.getRoot().listMaterials()[0]!;
assert.equal(material.getBaseColorTexture(),material.getEmissiveTexture());
assert.deepEqual([material.getBaseColorTextureInfo()!.getWrapS(),material.getBaseColorTextureInfo()!.getWrapT(),material.getBaseColorTextureInfo()!.getMagFilter(),material.getBaseColorTextureInfo()!.getMinFilter()],[33071,33648,9728,9728]);
assert.deepEqual([material.getEmissiveTextureInfo()!.getWrapS(),material.getEmissiveTextureInfo()!.getWrapT(),material.getEmissiveTextureInfo()!.getMagFilter(),material.getEmissiveTextureInfo()!.getMinFilter()],[10497,33071,9729,9729]);
const transform=material.getEmissiveTextureInfo()!.getExtension<KHRTextureTransform.Transform>("KHR_texture_transform")!;
assert.deepEqual(transform.getOffset(),expected.emissive.offset);
assert.deepEqual(transform.getScale(),expected.emissive.scale);
assert.equal(transform.getRotation(),expected.emissive.rotation);
assert.equal(transform.getTexCoord(),expected.emissive.channel);
(globalThis as {self?: typeof globalThis}).self=globalThis;
if (!globalThis.ProgressEvent) Object.assign(globalThis, { ProgressEvent: class extends Event {} });
const loader = new GLTFLoader();
loader.register(parser => { (parser as unknown as { textureLoader: unknown }).textureLoader={load: (_url: string, done: (texture: THREE.Texture) => void) => done(new THREE.Texture())}; return {name:"fixture-texture"}; });
const parsed=await loader.parseAsync(JSON.stringify(document),"");
const mesh=parsed.scene.children[0] as THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
assert.deepEqual([...mesh.geometry.getAttribute("position").array],expected.positions);
assert.deepEqual([...mesh.geometry.getAttribute("uv").array],expected.uv0);
assert.deepEqual([...mesh.geometry.getAttribute("uv1").array],expected.uv1);
const base=mesh.material.map!,emissive=mesh.material.emissiveMap!;
assert.notEqual(base,emissive);
assert.deepEqual([base.wrapS,base.wrapT,base.magFilter,base.minFilter,base.channel],[THREE.ClampToEdgeWrapping,THREE.MirroredRepeatWrapping,THREE.NearestFilter,THREE.NearestFilter,0]);
assert.deepEqual([emissive.wrapS,emissive.wrapT,emissive.magFilter,emissive.minFilter,emissive.channel],[THREE.RepeatWrapping,THREE.ClampToEdgeWrapping,THREE.LinearFilter,THREE.LinearFilter,1]);
assert.deepEqual(emissive.offset.toArray(),expected.emissive.offset);
assert.deepEqual(emissive.repeat.toArray(),expected.emissive.scale);
assert.equal(emissive.rotation,expected.emissive.rotation);
const semanticsPath = path.replace("texture-instances-uv1.json", "texture-semantics.json");
const semantics = JSON.parse(readFileSync(semanticsPath, "utf8"));
const semanticSchema = JSON.parse(readFileSync(semanticsPath.replace(".json", ".schema.json"), "utf8"));
const validate = new Ajv({ strict: true }).compile(semanticSchema);
function checkContract(value: typeof semantics): void {
  assert.equal(validate(value), true);
  const images = new Set(value.images.map((image: { id: string }) => image.id));
  const textures = new Set(value.textures.map((texture: { id: string }) => texture.id));
  const sets = new Set(value.uvSets.map((set: { index: number }) => set.index));
  assert.equal(images.size, value.images.length);
  assert.equal(textures.size, value.textures.length);
  assert.equal(sets.size, value.uvSets.length);
  for (const texture of value.textures) assert.equal(images.has(texture.image), true);
  for (const set of value.uvSets) assert.equal(set.values.length, expected.positions.length / 3);
  for (const binding of Object.values(value.bindings) as { texture: string; texCoord: number; effectiveTexCoord: number; transform?: { texCoord: number } }[]) {
    assert.equal(textures.has(binding.texture), true);
    assert.equal(binding.effectiveTexCoord, binding.transform?.texCoord ?? binding.texCoord);
    assert.equal(sets.has(binding.effectiveTexCoord), true);
  }
}
checkContract(semantics);
assert.deepEqual(Buffer.from(semantics.images[0].bytesBase64, "base64"), Buffer.from(document.images[0].uri.split(",")[1], "base64"));
assert.deepEqual(semantics.uvSets[0].values.flat(), [...mesh.geometry.getAttribute("uv").array]);
assert.deepEqual(semantics.uvSets[1].values.flat(), [...mesh.geometry.getAttribute("uv1").array]);
assert.deepEqual(semantics.textures.map((texture: { image: string }) => texture.image), ["image-0","image-0"]);
assert.notDeepEqual(semantics.textures[0].sampler,semantics.textures[1].sampler);
for (const [index, info] of [material.getBaseColorTextureInfo()!, material.getEmissiveTextureInfo()!].entries()) {
  const sampler = semantics.textures[index].sampler;
  assert.deepEqual([sampler.wrapS, sampler.wrapT, sampler.magFilter, sampler.minFilter], [info.getWrapS(), info.getWrapT(), info.getMagFilter(), info.getMinFilter()]);
}

assert.equal(semantics.bindings.baseColor.effectiveTexCoord,base.channel);
assert.equal(semantics.bindings.emissive.effectiveTexCoord,emissive.channel);
assert.deepEqual(semantics.bindings.emissive.transform.offset,emissive.offset.toArray());
assert.deepEqual(semantics.bindings.emissive.transform.scale,emissive.repeat.toArray());
assert.equal(semantics.bindings.emissive.transform.rotation,emissive.rotation);
for (const mutate of [
  (bad: typeof semantics) => { bad.textures[1].id = bad.textures[0].id; },
  (bad: typeof semantics) => { bad.textures[1].image = "missing"; },
  (bad: typeof semantics) => { bad.uvSets.pop(); },
  (bad: typeof semantics) => { bad.bindings.emissive.effectiveTexCoord = 0; },
  (bad: typeof semantics) => { bad.uvSets[1].values.pop(); },
]) { const bad = structuredClone(semantics); mutate(bad); assert.throws(() => checkContract(bad)); }
console.log("Two texture instances, shared image, UV0/UV1, sampler settings and UV1 transform agree with Three, glTF Transform and PNG.");

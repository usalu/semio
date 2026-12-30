import { readFile } from "node:fs/promises";
import { LoadingManager, Texture } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { PNG } from "pngjs";

globalThis.ProgressEvent ??= class ProgressEvent { constructor(type, init) { this.type = type; Object.assign(this, init); } };
const fixture = JSON.parse(await readFile(new URL("./file-set.json", import.meta.url), "utf8"));
const resources = new Map(fixture.resources.map(({ path, bytes }) => [path, `data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`]));
const manager = new LoadingManager();
manager.setURLModifier((uri) => resources.get(decodeURIComponent(uri)) ?? uri);
const gltf = await new GLTFLoader(manager).parseAsync(JSON.stringify(fixture.document), "");
const actual = Array.from(gltf.scene.children[0].geometry.attributes.position.array);
if (JSON.stringify(actual) !== JSON.stringify(fixture.positions)) throw new Error("External glTF geometry differs from fixture");
process.stdout.write("external glTF geometry agrees with Three.js\n");

const textured = JSON.parse(await readFile(new URL("./file-set-texture.json", import.meta.url), "utf8"));
const image = PNG.sync.read(Buffer.from(textured.resources[1].bytes));
if (image.width !== textured.image.width || image.height !== textured.image.height || JSON.stringify([...image.data]) !== JSON.stringify(textured.image.rgba)) throw new Error("PNG pixels differ from fixture");
const textureResources = new Map(textured.resources.map(({ path, bytes }) => [path, `data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`]));
const textureManager = new LoadingManager();
textureManager.setURLModifier((uri) => textureResources.get(decodeURIComponent(uri)) ?? uri);
textureManager.addHandler(/texture%20colors\.png$/, { load: (_url, done) => done(new Texture()) });
globalThis.self ??= globalThis;
const texturedGltf = await new GLTFLoader(textureManager).parseAsync(JSON.stringify(textured.document), "");
const texturedMesh = texturedGltf.scene.children[0];
if (JSON.stringify([...texturedMesh.geometry.attributes.position.array]) !== JSON.stringify(textured.positions) || JSON.stringify([...texturedMesh.geometry.attributes.uv.array]) !== JSON.stringify(textured.uv) || !texturedMesh.material.map) throw new Error("Textured glTF geometry, UV or material differs from fixture");
process.stdout.write("external textured glTF geometry and UVs agree with Three.js; PNG colors agree with pngjs\n");

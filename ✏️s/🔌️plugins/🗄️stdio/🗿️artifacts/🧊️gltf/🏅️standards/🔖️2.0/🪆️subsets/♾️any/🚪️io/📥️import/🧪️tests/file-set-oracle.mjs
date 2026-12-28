import { readFile } from "node:fs/promises";
import { LoadingManager } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

globalThis.ProgressEvent ??= class ProgressEvent { constructor(type, init) { this.type = type; Object.assign(this, init); } };
const fixture = JSON.parse(await readFile(new URL("./file-set.json", import.meta.url), "utf8"));
const resources = new Map(fixture.resources.map(({ path, bytes }) => [path, `data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`]));
const manager = new LoadingManager();
manager.setURLModifier((uri) => resources.get(decodeURIComponent(uri)) ?? uri);
const gltf = await new GLTFLoader(manager).parseAsync(JSON.stringify(fixture.document), "");
const actual = Array.from(gltf.scene.children[0].geometry.attributes.position.array);
if (JSON.stringify(actual) !== JSON.stringify(fixture.positions)) throw new Error("External glTF geometry differs from fixture");
process.stdout.write("external glTF geometry agrees with Three.js\n");

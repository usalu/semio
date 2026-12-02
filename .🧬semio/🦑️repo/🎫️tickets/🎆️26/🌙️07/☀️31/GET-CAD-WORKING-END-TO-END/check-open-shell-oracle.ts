import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

/** 🧭️ Checks the mounted CAD open-shell witness with the repository's Three.js OBJ parser. */
const root = resolve(import.meta.dir, "../../../../../../..");
const renderer = createRequire(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/package.json"));
const { OBJLoader } = await import(pathToFileURL(renderer.resolve("three/addons/loaders/OBJLoader.js")).href);
const { Box3, Vector3 } = await import(pathToFileURL(renderer.resolve("three")).href);
const source = resolve(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj");
const corpus = resolve(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json");
const witness = (await Bun.file(corpus).json()).intrinsicGeometry;
const shell = new OBJLoader().parse(await Bun.file(source).text());
const count = shell.children.reduce((total, child) => total + child.geometry.getAttribute("position").count, 0);
const box = new Box3().setFromObject(shell);
const bounds = [box.min.toArray(), box.max.toArray()];
const translated = box.translate(new Vector3(...witness.translation));
const translatedBounds = [translated.min.toArray(), translated.max.toArray()];
assert.equal(count / 3, witness.triangleCount);
assert.equal(count, witness.positionCount);
assert.deepEqual(bounds, witness.bounds);
assert.deepEqual(translatedBounds, witness.translatedBounds);
console.log(JSON.stringify({ bounds, translatedBounds, triangles: count / 3, positions: count }));

import { loadCatalogFromFiles } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { modelOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { qualityOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { tessellate, poseModel } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { sceneOf } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
const cat = await loadCatalogFromFiles(undefined, undefined, new Set(["basketball-player"]));
const asset = cat.assets[0]!;
let t = performance.now();
const doc = await modelOf(asset, { scale: 100, view: "light-solid", style: "realistic", poses: [], clips: ["dribble"] });
console.log("modelOf ms", performance.now() - t, doc.scenes?.map((s) => s.id), doc.animations.map((a) => [a.id, a.durationS, a.channels.length]));
t = performance.now();
const sid = undefined;
const tess = await tessellate(doc, qualityOf(asset, 100), undefined, {});
console.log("tess ms", performance.now() - t, tess.skins.length, tess.meshes.length, tess.nodes.length);
const scene = sceneOf(tess);
console.log("scene", scene.primitives.length, "skinned", scene.primitives.filter((p) => p.skin >= 0).length, "joints", scene.jointCount, "verts", scene.vertices.length / 10, "idx", scene.indices.length, scene.materials.map((m) => m.id));
t = performance.now();
for (let i = 0; i < 100; i++) poseModel(tess, { animation: "dribble", timeS: i / 200 });
console.log("poseModel ms/call", (performance.now() - t) / 100);
console.log(scene.primitives.slice(0, 5).map((p) => [p.node, p.skin, p.materialIndex, p.vertexCount]));
const used = new Set(scene.primitives.map((p) => p.materialIndex));
for (const i of used) { const m = tess.materials[i]!; console.log(i, m.id, JSON.stringify(m.title), m.baseColor, m.unlit, m.alphaMode); }
console.log(tess.variants.map((v) => v.id), tess.nodes.length, scene.primitives.map((p) => p.mode + ":" + p.node).join(","));
import { frameOf, boundsOf, cameraOf } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
for (const tt of [0, 0.25]) { const fr = frameOf(scene, { pose: { animation: "dribble", timeS: tt }, camera: cameraOf(), aspect: 1 }); console.log(JSON.stringify(boundsOf(scene, fr))); }
console.log(tess.nodes[0], tess.animations[0].channels.slice(0,3).map(c=>JSON.stringify(c).slice(0,200)));

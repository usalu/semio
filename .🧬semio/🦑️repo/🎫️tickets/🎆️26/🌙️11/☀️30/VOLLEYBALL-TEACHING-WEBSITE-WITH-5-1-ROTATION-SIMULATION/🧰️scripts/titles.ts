import { loadStaffage } from "/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";
import { loadFigure } from "/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
const asset = (await loadStaffage(undefined, undefined, new Set(["doctor-with-clipboard"]))).assets[0]!;
const m = await loadFigure({ asset, scale: 500, clips: "all" });
const used = [...new Set(m.scene.primitives.map((p) => p.materialIndex))];
console.log(used.map((i) => `${i}:${m.materialTitles[i]}`).join("\n"));
console.log("skinned", m.skinned.reduce((a, b) => a + b, 0), "of", m.scene.primitives.length, "rigidNodes", m.rigidNodes.length, "joints", m.jointRows, "clips", [...m.clips.keys()], m.scene.vertices.length / 10, "verts");

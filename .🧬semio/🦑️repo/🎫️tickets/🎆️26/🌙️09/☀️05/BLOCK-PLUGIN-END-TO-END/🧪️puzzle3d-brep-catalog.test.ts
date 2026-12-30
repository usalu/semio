import assert from "node:assert/strict";
import { zipSync } from "fflate";
import { catalogBrep3dKind } from "./🧪️puzzle3d-brep-catalog.ts";

const bytes = Buffer.from([0x67, 0x6c, 0x54, 0x46, 1, 2, 3]);
const preview = "data:model/gltf-binary;base64," + bytes.toString("base64");
const authored = (url: string, suffix: string[] = []) => ({
  id: "brep-part", label: "BRep part", representations: ["", url, ...suffix].map(url => ({ url })),
});
const json = (...objectKinds: ReturnType<typeof authored>[]) => Buffer.from(JSON.stringify({ objectKinds }));
const zip = (part = bytes) => Buffer.from(zipSync({
  "catalog.json": json(authored("semio-catalog:meshes/1.glb")),
  "meshes/1.glb": part,
}));
assert.deepEqual(catalogBrep3dKind(json(authored(preview)), preview), {
  id: "brep-part", label: "BRep part", isZip: false, preview: bytes,
});
assert.deepEqual(catalogBrep3dKind(zip(), preview), {
  id: "brep-part", label: "BRep part", isZip: true, preview: bytes,
});
assert.throws(() => catalogBrep3dKind(json(authored("mesh://different", [preview])), preview), /first playable/);
assert.throws(() => catalogBrep3dKind(json(authored(preview), authored(preview)), preview), /exactly one/i);
assert.throws(() => catalogBrep3dKind(zip(Buffer.from("different")), preview), /exact BRep GLB/);
assert.throws(() => catalogBrep3dKind(json(authored("semio-catalog:meshes/1.glb")), preview), /exact BRep GLB/);
console.log("Puzzle3D catalog BRep oracle verified inline and ZIP carrier matching, plus four refusals");

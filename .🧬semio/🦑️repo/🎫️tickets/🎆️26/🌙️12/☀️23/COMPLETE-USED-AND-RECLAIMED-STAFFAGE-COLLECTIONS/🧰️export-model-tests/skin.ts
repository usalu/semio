import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { writeGlb } = await import(S + "/🔨️modules/📤️export/🧊️glb/🟦️.ts");
const { modelOf } = await import(S + "/🔨️modules/🧊️volume/🟦️.ts");
const asset = JSON.parse(readFileSync(S + "/🗂️catalog/👤️humans/parent-with-stroller/🔣️.json", "utf8")).asset;
const glb: Uint8Array = await writeGlb(asset, { style: "realistic", pose: asset.poses[0].id });
const view = new DataView(glb.buffer, glb.byteOffset);
const json = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + view.getUint32(12, true))));
const bin = 20 + view.getUint32(12, true) + 8;
for (const [i, node] of json.nodes.entries()) {
  if (!/exposed-neck/.test(node.name ?? "")) continue;
  const parent = json.nodes.find((n: any) => n.children?.includes(i));
  const prim = json.meshes[node.mesh]?.primitives[0];
  let joints = "";
  if (node.skin !== undefined && prim) {
    const acc = json.accessors[prim.attributes.JOINTS_0], w = json.accessors[prim.attributes.WEIGHTS_0];
    const at = (a: any) => bin + (json.bufferViews[a.bufferView].byteOffset ?? 0) + (a.byteOffset ?? 0);
    const used = new Set<string>();
    const stride = json.bufferViews[acc.bufferView].byteStride ?? (acc.componentType === 5121 ? 4 : 8);
    for (let v = 0; v < acc.count; v++) for (let k = 0; k < 4; k++) {
      const off = at(w) + v * (json.bufferViews[w.bufferView].byteStride ?? 16) + k * 4;
      if (view.getFloat32(off, true) > 0) used.add(json.nodes[json.skins[node.skin].joints[acc.componentType === 5121 ? view.getUint8(at(acc) + v * stride + k) : view.getUint16(at(acc) + v * stride + k * 2, true)]].name);
    }
    joints = [...used].join(",");
  }
  console.log(node.name, "parent", parent?.name, "skin", node.skin, "weighted joints", joints);
}
console.log(json.nodes.filter((n: any) => n.mesh !== undefined).length, json.nodes.filter((n: any) => n.mesh !== undefined).slice(0, 8).map((n: any) => [n.name, n.skin, json.meshes[n.mesh].name]));
console.log(json.meshes.filter((m: any) => /neck/.test(m.name ?? "")).map((m: any) => m.name), json.nodes.filter((n: any) => /neck/.test(n.name ?? "")).map((n: any) => [n.name, n.mesh, n.skin]));
console.log("SKINS", json.skins?.length);
for (const n of json.nodes.filter((n: any) => n.skin !== undefined && /^s50-body/.test(n.name ?? ""))) {
  for (const prim of json.meshes[n.mesh].primitives) { const a = json.accessors[prim.attributes.JOINTS_0], w = json.accessors[prim.attributes.WEIGHTS_0];
  const va = json.bufferViews[a.bufferView], vw = json.bufferViews[w.bufferView];
  const used = new Set<string>();
  for (let v = 0; v < a.count; v++) for (let k = 0; k < 4; k++) {
    const x = view.getFloat32(bin + (vw.byteOffset ?? 0) + (w.byteOffset ?? 0) + v * (vw.byteStride ?? 16) + k * 4, true);
    if (x > 0) { const off = bin + (va.byteOffset ?? 0) + (a.byteOffset ?? 0); const j = a.componentType === 5121 ? view.getUint8(off + v * (va.byteStride ?? 4) + k) : view.getUint16(off + v * (va.byteStride ?? 8) + k * 2, true); used.add(json.nodes[json.skins[n.skin].joints[j]].name + "=" + x.toFixed(2)); }
  }
  console.log("SKINNED", n.name, [...used].join(" ")); }
}

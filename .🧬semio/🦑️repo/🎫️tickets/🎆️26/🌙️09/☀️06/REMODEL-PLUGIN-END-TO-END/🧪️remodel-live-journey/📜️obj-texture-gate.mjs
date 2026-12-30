/** 🧪️ Independently reads the OBJ ZIP, its referenced PNG, and expanded mesh geometry. */
import { createRequire } from "node:module";
const load = createRequire(import.meta.url);
const { unzipSync, strFromU8 } = load("fflate");
const sharp = load("sharp");

export async function inspectTexturedObj(bytes) {
  const entries = unzipSync(new Uint8Array(bytes));
  const names = Object.keys(entries), one = suffix => {
    const found = names.filter(name => name.toLowerCase().endsWith(suffix));
    if (found.length !== 1) throw new Error(`expected one ${suffix}: ${names}`);
    return found[0];
  };
  const obj = one(".obj"), mtl = one(".mtl"), material = strFromU8(entries[mtl]);
  const texture = /^map_Kd (.+)$/m.exec(material)?.[1].trim();
  if (!texture || !entries[texture]) throw new Error(`missing material texture ${texture}`);
  const image = await sharp(Buffer.from(entries[texture])).metadata();
  if (image.format !== "png") throw new Error(`expected PNG, got ${image.format}`);
  const { OBJLoader } = await import("three/examples/jsm/loaders/OBJLoader.js");
  const positions = [];
  new OBJLoader().parse(strFromU8(entries[obj])).traverse(child => {
    if (child.isMesh) for (const value of child.geometry.getAttribute("position").array) positions.push(value);
  });
  if (!positions.length || positions.length % 9) throw new Error("missing triangle geometry");
  return { entries: names, width: image.width, height: image.height, triangles: positions.length / 9, positions };
}

/** ⚖️ The same model must keep its geometry while the actual texture becomes 1024 square. */
export function verifyObjTexturePair(original, resized, expectedTriangles) {
  if (original.width !== 2048 || original.height !== 2048 || resized.width !== 1024 || resized.height !== 1024) throw new Error(`unexpected texture dimensions: ${original.width}x${original.height} -> ${resized.width}x${resized.height}`);
  if (!Number.isSafeInteger(expectedTriangles) || expectedTriangles <= 0 || original.triangles !== expectedTriangles || resized.triangles !== expectedTriangles || original.positions.length !== resized.positions.length || original.positions.some((value, i) => value !== resized.positions[i])) throw new Error("OBJ geometry changed or disagrees with Results");
  return { original: [original.width, original.height], resized: [resized.width, resized.height], triangles: expectedTriangles, entries: resized.entries };
}

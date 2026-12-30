import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(process.env.SEMIO_PLAYGROUND_COPY ? resolve(process.env.SEMIO_PLAYGROUND_COPY, "package.json") : import.meta.url);

/** 🧊️ Independently parses indexed geometry and decodes a referenced texture. */
export async function reconstructionMeshWitnessV1(bytes) {
  const { NodeIO } = require("@gltf-transform/core");
  const sharp = require("sharp");
  const document = await new NodeIO().readBinary(new Uint8Array(bytes));
  const hash = createHash("sha256");
  let vertices = 0, triangles = 0, textures = 0;
  const meshes = document.getRoot().listMeshes();
  for (const node of document.getRoot().listNodes()) {
    const mesh = node.getMesh();
    if (mesh) hash.update(JSON.stringify([meshes.indexOf(mesh), node.getWorldMatrix()]));
  }
  for (const mesh of meshes) {
    for (const primitive of mesh.listPrimitives()) {
      const position = primitive.getAttribute("POSITION"), indices = primitive.getIndices();
      if (!position || !indices || primitive.getMode() !== 4 || indices.getCount() < 3 || indices.getCount() % 3) throw Error("Reconstruction lacks indexed triangles");
      vertices += position.getCount(); triangles += indices.getCount() / 3;
      for (const accessor of [position, indices]) {
        const array = accessor.getArray();
        if (!array) throw Error("Reconstruction accessor has no data");
        hash.update(`${accessor.getType()}:${accessor.getComponentType()}:${accessor.getCount()}:`);
        hash.update(Buffer.from(array.buffer, array.byteOffset, array.byteLength));
      }
      const image = primitive.getMaterial()?.getBaseColorTexture()?.getImage();
      if (image?.length) { await sharp(Buffer.from(image), { failOn: "error" }).stats(); textures++; }
    }
  }
  if (!vertices || !triangles || !textures) throw Error("Reconstruction lacks textured geometry");
  return { vertices, triangles, geometrySha256: hash.digest("hex"), textures };
}

/** 🔎️ Requires identical parsed geometry and a decoded referenced texture in each export. */
export function sameReconstructionWitnessV1(reference, actual) {
  return Boolean(reference && actual && Number.isSafeInteger(reference.vertices) && reference.vertices > 0 &&
    Number.isSafeInteger(reference.triangles) && reference.triangles > 0 && Number.isSafeInteger(reference.textures) && reference.textures > 0 &&
    /^[0-9a-f]{64}$/.test(reference.geometrySha256 ?? "") && actual.vertices === reference.vertices && actual.triangles === reference.triangles &&
    actual.geometrySha256 === reference.geometrySha256 && Number.isSafeInteger(actual.textures) && actual.textures > 0);
}

import assert from "node:assert/strict";
import { strFromU8, unzipSync } from "fflate";

type CatalogKind = { id: string; label: string; representations: { url: string }[] };

export function catalogBrep3dKind(bytes: Buffer, previewUrl: string) {
  const carrierPrefix = "data:model/gltf-binary;base64,";
  assert.ok(previewUrl.startsWith(carrierPrefix));
  const isZip = bytes.subarray(0, 4).equals(Buffer.from([0x50, 0x4b, 3, 4]));
  const archive = isZip ? unzipSync(bytes) : undefined;
  const manifest = archive ? archive["catalog.json"] : bytes;
  assert.ok(manifest, "Puzzle3D ZIP lacks catalog.json");
  const source = JSON.parse(strFromU8(manifest)) as { objectKinds: CatalogKind[] };
  assert.ok(Array.isArray(source.objectKinds), "Puzzle3D catalog lacks object kinds");
  const preview = Buffer.from(previewUrl.slice(carrierPrefix.length), "base64");
  const kinds = source.objectKinds.filter(kind => {
    const first = kind.representations?.find(row => row.url.trim() !== "");
    if (first?.url === previewUrl) return true;
    const prefix = "semio-catalog:";
    if (!first?.url.startsWith(prefix)) return false;
    const path = first.url.slice(prefix.length);
    if (!/^meshes\/[0-9]+\.glb$/.test(path)) return false;
    const member = archive?.[path];
    return member !== undefined && Buffer.from(member).equals(preview);
  });
  assert.equal(kinds.length, 1, "Exactly one exported Puzzle3D kind must have the exact BRep GLB as its first playable representation");
  const [{ id, label }] = kinds;
  assert.ok(typeof id === "string" && id.length > 0);
  assert.ok(typeof label === "string" && label.length > 0);
  return { id, label, isZip, preview };
}

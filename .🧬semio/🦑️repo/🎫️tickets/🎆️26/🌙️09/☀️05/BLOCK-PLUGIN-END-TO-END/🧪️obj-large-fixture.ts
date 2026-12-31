import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { PNG } from "pngjs";
import { NodeIO } from "@gltf-transform/core";
import { Color, SRGBColorSpace } from "three";

const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";

export async function largeObjCatalogFixture() {
  const fixture = JSON.parse(readFileSync(resolve(renderer, "🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json"), "utf8"));
  const png = new PNG({ width: 640, height: 640 });
  let random = 0x592c31e7;
  for (let i = 0; i < png.data.length; i += 4) {
    for (let channel = 0; channel < 3; channel++) {
      random ^= random << 13;
      random ^= random >>> 17;
      random ^= random << 5;
      png.data[i + channel] = random & 255;
    }
    png.data[i + 3] = 255;
  }
  const image = PNG.sync.write(png);
  assert.ok(image.length > 750_000, "actual compressed image must exceed inline GLB ceiling");
  assert.deepEqual(PNG.sync.read(image).data, png.data);
  const records = (fixture.cases[0].manifest.files as { path: string; mediaType?: string }[])
    .map(row => ({ ...row, path: row.path.split("/").at(-1)! }));
  const { phong } = fixture.oracle;
  const mtl = fixture.oracle.mtl.replace("map_Kd textures/checker.png", "map_Kd checker.png")
    .replace("newmtl painted\n", "newmtl painted\n" + phong.statements.join("\n") + "\n");
  const source = [Buffer.from(fixture.oracle.obj), Buffer.from(mtl), image];

  const picks = records.map((row, i) => ({
    name: row.path, mimeType: row.mediaType ?? "text/plain", buffer: source[i]!,
  }));
  const files = picks.map(pick => new File([Uint8Array.from(pick.buffer)], pick.name, { type: pick.mimeType }));
  const { modelObjFileSetV1 } = await import(resolve(renderer, "🛠️ShellHelpers/🧊️model-file/🟦️.ts"));
  const [model] = await modelObjFileSetV1(files, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model, JSON.stringify(model));
  const bytes = Buffer.from(await model.file.arrayBuffer());
  assert.ok(bytes.length > 1_048_576 && bytes.length < 3 * 1024 * 1024);
  return { bytes, picks, image, records, source, emissive: phong.emissive as [number, number, number] };
}

export async function verifyLargeObjCatalogGlb(glb: Uint8Array, fixture: Awaited<ReturnType<typeof largeObjCatalogFixture>>) {
  const { image, records, source } = fixture;
  const words = new DataView(glb.buffer, glb.byteOffset, glb.byteLength);
  const jsonLength = words.getUint32(12, true);
  const json = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + jsonLength)).trim());
  const binStart = 28 + jsonLength;
  assert.equal(words.getUint32(binStart - 4, true), 0x004e4942);
  const carrier = json.extensions?.SEMIO_obj_source;
  assert.equal(carrier?.version, 1);
  assert.equal(carrier.files.length, source.length);
  for (let i = 0; i < records.length; i++) {
    const row = carrier.files.find((item: { path: string }) => item.path === records[i].path);
    assert.ok(row);
    const view = json.bufferViews[row.bufferView];
    assert.equal(view.byteLength, source[i].length);
    assert.deepEqual(Buffer.from(glb.subarray(binStart + (view.byteOffset ?? 0), binStart + (view.byteOffset ?? 0) + view.byteLength)), source[i]);
  }
  const parsed = await new NodeIO().readBinary(glb);
  const textured = parsed.getRoot().listMaterials().find(material => material.getName() === "painted");
  const textureBytes = textured?.getBaseColorTexture()?.getImage();
  assert.ok(textureBytes);
  assert.deepEqual(Buffer.from(textureBytes), image);
  const tint = new Color().setRGB(...fixture.emissive, SRGBColorSpace);
  tint.toArray().forEach((value, index) => assert.ok(Math.abs(textured!.getEmissiveFactor()[index]! - value) < 1e-6));
}

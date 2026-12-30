/** 🖼️ Checks Original picture wire metadata independently against Sharp decoder metadata. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import sharp from "sharp";
import { admitsCanvasOriginalPicture, canvasOriginalImageInfo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📦️original-port/🟦️.ts";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖼️original-cap/original-picture.json", "utf8"));
const schema = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧬️.json", "utf8"));
const picture = schema.definitions.original.properties.picture;
const validate = new Ajv().compile(picture);
const codec = { "image/png": "png", "image/jpeg": "jpeg", "image/gif": "gif", "image/webp": "webp" };
assert.equal(validate({ mediaType: "image/svg+xml", upright: [400, 200] }), false);
assert.equal(validate({ mediaType: "image/gif", upright: [400] }), false);
assert.equal(admitsCanvasOriginalPicture({ mediaType: "image/gif", upright: [400, 200, 1] }), false);
for (const row of fixture.cases) {
  const descriptor = { mediaType: row.mediaType, upright: row.upright };
  assert.equal(validate(descriptor), row.id !== "png-side", row.id);
  assert.equal(admitsCanvasOriginalPicture(descriptor), row.open, row.id);
  if (!row.open) continue;
  let image = sharp({ create: { width: row.upright[0], height: row.upright[1], channels: 3, background: "#286a9c" } });
  if (row.id === "rotated") image = image.withMetadata({ orientation: 6 });
  const bytes = await image.toFormat(codec[row.observedMime]).toBuffer();
  const wire = canvasOriginalImageInfo(bytes);
  const external = await sharp(bytes).metadata();
  assert.equal(wire.mediaType, row.observedMime, row.id);
  assert.deepEqual([wire.width, wire.height], [external.autoOrient.width, external.autoOrient.height], row.id);
  const { info } = await sharp(bytes).autoOrient().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height], row.decodedExtent, row.id);
  assert.equal(wire.mediaType === descriptor.mediaType && info.width === descriptor.upright[0] &&
    info.height === descriptor.upright[1], row.paint, row.id);
}
const gifRisk = Buffer.from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7", "base64");
gifRisk.writeUInt16LE(4097, 6);
gifRisk.writeUInt16LE(4096, 8);
assert.throws(() => canvasOriginalImageInfo(gifRisk), /canvas-original\.extent|reference-image-source-pixel-credits/u);
console.log("Ajv validated the wire and the browser sniffer agreed with Sharp on real PNG, JPEG, GIF, and WebP files and an EXIF rotation.");

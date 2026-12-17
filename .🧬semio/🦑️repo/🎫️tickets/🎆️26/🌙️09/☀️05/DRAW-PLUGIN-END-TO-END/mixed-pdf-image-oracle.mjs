/** 🖼️ Checks image streams and their painting reference in a downloaded Draw PDF. */
import assert from "node:assert/strict";

export function assertMixedPdfImage(bytes, raster, expected, tolerance = 0) {
  const source = bytes.toString("latin1");
  assert(source.startsWith("%PDF-1.4"));
  const images = new Map();
  for (const match of source.matchAll(/^(\d+) 0 obj\r?\n<<([^\r\n]*\/Subtype \/Image[^\r\n]*)>>\r?\nstream\r?\n/gm)) {
    const dictionary = match[2];
    const length = Number(dictionary.match(/\/Length (\d+)/)?.[1]);
    assert(Number.isSafeInteger(length));
    const offset = match.index + match[0].length;
    assert(source.slice(offset + length).match(/^\r?\nendstream/));
    images.set(match[1], { dictionary, data: bytes.subarray(offset, offset + length) });
  }
  assert.equal(images.size, 2);
  const rgb = [...images.entries()].find(([, image]) => image.dictionary.includes("/ColorSpace /DeviceRGB"));
  assert(rgb);
  const [id, image] = rgb;
  const maskId = image.dictionary.match(/\/SMask (\d+) 0 R/)?.[1];
  const mask = images.get(maskId);
  assert(mask?.dictionary.includes("/ColorSpace /DeviceGray"));
  for (const entry of [image, mask]) {
    assert.equal(Number(entry.dictionary.match(/\/Width (\d+)/)?.[1]), raster.width);
    assert.equal(Number(entry.dictionary.match(/\/Height (\d+)/)?.[1]), raster.height);
    assert.match(entry.dictionary, /\/BitsPerComponent 8\b/);
  }
  const pixels = raster.width * raster.height;
  assert.equal(image.data.length, pixels * 3);
  assert.equal(mask.data.length, pixels);
  if (expected) {
    assert.equal(expected.length, pixels * 4);
    for (let pixel = 0; pixel < pixels; pixel++) {
      const sample = pixel * 4;
      assert.equal(mask.data[pixel], expected[sample + 3]);
      for (let channel = 0; channel < 3; channel++) {
        assert(Math.abs(image.data[pixel * 3 + channel] - expected[sample + channel]) <= tolerance);
      }
    }
  } else {
    assert(mask.data.every(value => value === 255));
    assert(image.data.every((value, index) => value === raster.color[index % 3]));
  }
  const resource = [...source.matchAll(new RegExp("/(Im[A-Za-z0-9]*) " + id + " 0 R", "g"))]
    .find(([, name]) => source.includes("/" + name + " Do"));
  assert(resource, "The page must paint the referenced image");
  return { width: raster.width, height: raster.height, pixels };
}

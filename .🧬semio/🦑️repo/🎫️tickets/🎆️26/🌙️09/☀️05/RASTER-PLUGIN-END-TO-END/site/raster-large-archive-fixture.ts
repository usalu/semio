import sharp from "sharp";
import fixture from "./raster-large-archive.fixture.json" with { type: "json" };

/** 🧪️ Creates deterministic, independent high-entropy editable pictures. */
export async function largeArchivePicturesV1() {
  const pictures: { name: string; png: Buffer; rgba: Buffer }[] = [];
  for (const [index, seed] of fixture.seeds.entries()) {
    let state = seed >>> 0;
    const rgba = Buffer.alloc(fixture.width * fixture.height * 4);
    for (let i = 0; i < rgba.length; i += 4) {
      for (let channel = 0; channel < 4; channel++) {
        state ^= state << 13; state ^= state >>> 17; state ^= state << 5;
        rgba[i + channel] = channel === 3 && index >= fixture.seeds.length - 2 ? 255 : (state >>> 24) & 255;
      }
    }
    const png = await sharp(rgba, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).png().toBuffer();
    pictures.push({ name: `large-layer-${index + 1}.png`, png, rgba });
  }
  return pictures;
}

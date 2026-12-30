import sharp from "sharp";
import fixture from "../../../../../../../✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };
import { verifyEditedDemoSvgV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/📤️export/📐️svg.ts";

export async function verifyDemoSvgV1(file, signal, width) {
  verifyEditedDemoSvgV1(file, signal, width);
  if (!Number.isSafeInteger(width) || width < 1 || width > 100 || file.content.byteLength > 2 * 1024 * 1024) throw Error("The Demo SVG exceeds the raster witness bounds");
  const scale = 4, height = fixture.height, margin = fixture.margin;
  const { data, info } = await sharp(Buffer.from(file.content), { density: 72 * scale, limitInputPixels: 1024 * 1024 }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  signal.throwIfAborted();
  if (info.width !== (width + margin * 2) * scale || info.height !== (height + margin * 2) * scale || info.channels !== 4) throw Error("The Demo SVG raster extent differs");
  const center = (Math.round((margin + height / 2) * scale) * info.width + Math.round((margin + width / 2) * scale)) * 4;
  if (data[center + 3] !== 0) throw Error("The Demo SVG interior is not transparent");
  const points = [[margin + width / 2, margin], [margin + width / 2, margin + height], [margin, margin + height / 2], [margin + width, margin + height / 2]];
  for (const [x, y] of points) {
    let dark = false;
    for (let dy = -3; dy <= 3; dy++) for (let dx = -3; dx <= 3; dx++) {
      const at = ((Math.round(y * scale) + dy) * info.width + Math.round(x * scale) + dx) * 4;
      if (data[at + 3] >= 64 && data[at] < 64 && data[at + 1] < 64 && data[at + 2] < 64) dark = true;
    }
    if (!dark) throw Error("The Demo SVG does not paint all four expected dark edges");
  }
}

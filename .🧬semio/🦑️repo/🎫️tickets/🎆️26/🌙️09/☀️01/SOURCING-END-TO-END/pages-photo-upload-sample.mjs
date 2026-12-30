import { createHash } from "node:crypto";
import png from "pngjs";
import sample from "./picked-blob-request-dec28.json" with { type: "json" };

import drop from "./bound-attachment-drop-dec28.json" with { type: "json" };

export function photoUploadFixture(kind = "chooser") {
  const dropped = kind === "drop";
  const image = new png.PNG({ width: sample.width, height: sample.height });
  image.data.set(dropped ? drop.color : sample.color);
  const bytes = png.PNG.sync.write(image);
  return { name: dropped ? drop.file : sample.name, mediaType: sample.mediaType, bytes, sha256: createHash("sha256").update(bytes).digest("hex") };
}

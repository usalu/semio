import sharp from "sharp";
import { readFileSync, writeFileSync } from "node:fs";

const scope = "✏️s/🔌️plugins/📑️tender/formats/tests/";
const png = JSON.parse(readFileSync(scope + "gaeb-media.json", "utf8")).base64;
const surface = { create: { width: 3, height: 2, channels: 3, background: "#124c89" } };
const jpeg = (await sharp(surface).jpeg().toBuffer()).toString("base64");
const gif = (await sharp(surface).gif().toBuffer()).toString("base64");
writeFileSync(scope + "gaeb-graphics.json", JSON.stringify({
  source: "nested-tender.json",
  media: [
    { position: 0, name: "Position 1.png", base64: png, type: "image/png", context: "01.02.03" },
    { position: 1, name: "Window & frame.jpeg", base64: jpeg, type: "image/jpeg", context: "01.02.04 · Title only, Köln Next line" },
    { position: 2, name: "Assembly.gif", base64: gif, type: "image/gif", context: "01.05.06" },
    { position: 0, name: "Second level.png", base64: png, type: "image/png", context: "01.02.03" },
  ],
}, null, 2) + "\n");

/** 🧫️ Writes the WebP fixtures of the image card from its PNG fixture with sharp (libwebp). Run from the repository root. */
import sharp from "sharp";

const fixtures = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🖼️image/🧫️fixtures";
await sharp(`${fixtures}/alpha.png`).webp({ lossless: true }).toFile(`${fixtures}/lossless.webp`);
await sharp(`${fixtures}/alpha.png`).webp({ quality: 90 }).toFile(`${fixtures}/lossy.webp`);

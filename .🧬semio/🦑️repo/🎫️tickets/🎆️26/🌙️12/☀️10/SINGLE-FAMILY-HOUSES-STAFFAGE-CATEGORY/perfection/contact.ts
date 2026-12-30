/** 🎞️ Contact sheet of PNG files, each trimmed: `bun contact.ts <out.png> <columns> <file>…`. */
import sharp from "../../../../../../../../node_modules/sharp";
const [out, columns, ...files] = process.argv.slice(2);
const n = Number(columns), w = 1200, h = 900;
const parts = await Promise.all(files.map(async (file, i) => ({ input: await sharp(await sharp(file).trim().toBuffer()).resize(w, h, { fit: "contain", background: "#fff" }).png().toBuffer(), left: (i % n) * w, top: Math.floor(i / n) * h })));
await sharp({ create: { width: n * w, height: Math.ceil(files.length / n) * h, channels: 3, background: "#fff" } }).composite(parts).png().toFile(out!);

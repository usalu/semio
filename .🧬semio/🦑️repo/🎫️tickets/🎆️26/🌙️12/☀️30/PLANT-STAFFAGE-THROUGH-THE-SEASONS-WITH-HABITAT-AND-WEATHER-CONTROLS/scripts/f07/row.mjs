import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [out, l, t, w, h, z, ...srcs] = process.argv.slice(2);
const bufs = await Promise.all(srcs.map((s) => sharp(s).extract({ left: +l, top: +t, width: +w, height: +h }).resize({ width: Math.round(+w * +z), kernel: "lanczos3" }).png().toBuffer()));
const W = Math.round(+w * +z), H = Math.round(+h * +z);
await sharp({ create: { width: (W + 6) * bufs.length, height: H, channels: 3, background: "#ffffff" } }).composite(bufs.map((input, i) => ({ input, left: i * (W + 6), top: 0 }))).png().toFile(out);

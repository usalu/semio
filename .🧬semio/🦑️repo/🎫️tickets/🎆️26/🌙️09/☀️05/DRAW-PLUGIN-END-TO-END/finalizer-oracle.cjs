const fs = require("node:fs");
const { createRequire } = require("node:module");
const { PNG } = createRequire(process.cwd() + "/package.json")("pngjs");
const fixture = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️finalizer.tsv";
let count = 0;
for (const row of fs.readFileSync(fixture, "utf8").split("\n")) {
  if (!row || row.startsWith("#")) continue;
  const [w, h, key, pixels] = row.split("\t");
  const width = Number(w), height = Number(h), bytes = Buffer.from(pixels.split(",").map(Number));
  if (bytes.length !== width * height * 4 || Buffer.from(key).toString("utf8") !== key) throw Error("invalid fixture");
  const image = new PNG({ width, height });
  image.data = bytes;
  const decoded = PNG.sync.read(PNG.sync.write(image));
  if (decoded.width !== width || decoded.height !== height || !decoded.data.equals(bytes)) throw Error("PNG oracle mismatch");
  count++;
}
if (!count) throw Error("empty fixture");
console.log(`PNG oracle verified ${count} raster fixtures`);

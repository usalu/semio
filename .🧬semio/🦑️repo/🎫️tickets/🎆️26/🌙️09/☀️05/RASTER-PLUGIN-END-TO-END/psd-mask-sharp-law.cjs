const fs = require("node:fs");
const path = require("node:path");
const sharp = require("sharp");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "psd-samples.json"), "utf8"));
const get = id => law.cases.find(entry => entry.id === id).rgba;
async function main() {
  const source = Buffer.from(get("rgb8-layer"));
  for (const [id, values] of [["masked-layer", [255,64]], ["masked-outside-zero", [0,64]], ["disabled-mask", [255,255]]]) {
    const mask = Buffer.from(values.flatMap(value => [255,255,255,value]));
    const image = await sharp(source, {raw: {width: 2, height: 1, channels: 4}}).composite([{input: mask, raw: {width: 2, height: 1, channels: 4}, blend: "dest-in"}]).raw().toBuffer();
    const actual = [image[3], image[7]], expected = [get(id)[3], get(id)[7]];
    if (actual.some((value, index) => value !== expected[index])) throw new Error(id + " alpha mismatch: " + actual + " != " + expected);
  }
  process.stdout.write("3 PSD mask alpha vectors matched sharp\n");
}
main().catch(error => { console.error(error); process.exitCode = 1; });

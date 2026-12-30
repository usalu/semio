const fs = require("node:fs"), path = require("node:path"), sharp = require("sharp");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "psd-sample-bounds.json"), "utf8"));
async function main() {
  let checked = 0;
  for (const test of law.cases) for (const plane of test.planes) {
    const needed = law.width * law.height * test.depth / 8, bytes = Buffer.from(plane.bytes);
    let accepted = true;
    try { await sharp(bytes, { raw: { width: needed, height: 1, channels: 1 } }).raw().toBuffer(); } catch { accepted = false; }
    if (accepted !== (bytes.length >= needed)) throw new Error(`${test.id} channel ${plane.id}: ${accepted}`);
    checked++;
  }
  console.log(`${checked} channel extent checks matched sharp raw decoding`);
}
main().catch(error => { console.error(error); process.exitCode = 1; });

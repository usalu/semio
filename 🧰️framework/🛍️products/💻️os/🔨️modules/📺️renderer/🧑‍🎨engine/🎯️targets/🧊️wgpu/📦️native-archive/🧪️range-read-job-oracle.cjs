const fs = require("node:fs/promises");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");

async function main() {
  const law = JSON.parse(await fs.readFile(path.join(__dirname, "🧪️range-read-job.json")));
  const folder = await fs.mkdtemp(path.join(process.argv[2], "range-job-"));
  const file = Buffer.alloc(law.size, 21);
  const digest = bytes => Buffer.from(blake3(bytes)).toString("hex");
  let handle;
  let proof;
  try {
    await fs.writeFile(path.join(folder, "exact"), file);
    const opened = [];
    assert.equal(Boolean(proof), law.bodyBeforeCopy);
    for (const [index, source] of law.sources.entries()) {
      opened.push(index);
      try {
        handle = await fs.open(path.join(folder, source), "r");
        break;
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
      }
    }
    assert.deepEqual(opened, law.opened);
    assert.ok(handle);
    const metadata = await handle.stat();
    assert.ok(metadata.isFile());
    assert.equal(metadata.size, law.size);
    const pieces = [];
    let cursor = 0;
    while (cursor < law.size) {
      const fragment = Buffer.alloc(Math.min(256, law.size - cursor));
      const { bytesRead } = await handle.read(fragment, 0, fragment.length, cursor);
      assert.ok(bytesRead > 0);
      pieces.push(fragment.subarray(0, bytesRead));
      cursor += bytesRead;
    }
    const eof = Buffer.alloc(1);
    assert.equal((await handle.read(eof, 0, 1, cursor)).bytesRead, 0);
    const entire = Buffer.concat(pieces);
    assert.equal(digest(entire), digest(file));
    proof = Buffer.from(entire.subarray(law.from, law.to));
    assert.deepEqual(proof, file.subarray(law.from, law.to));
    assert.equal(Boolean(proof), law.bodyAfterAcknowledgement);
    assert.equal(proof.length, law.to - law.from);
    proof = undefined;
    assert.equal(Boolean(proof), law.bodyAfterRevocation);
    console.log("native range job fixture: " + opened.length + " scoped OS opens, " + pieces.length
      + " fragments, " + (law.to - law.from) + " verified response bytes");
  } finally {
    if (handle) await handle.close();
    await fs.rm(folder, { recursive: true, force: true });
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });

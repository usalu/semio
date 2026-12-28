import { strict as assert } from "node:assert";
import { readFileSync, mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { constants, deflateRawSync, inflateRawSync } from "node:zlib";
import { unzipSync, zipSync } from "fflate";

const [decoder, generated] = process.argv.slice(2);
const sample = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json", import.meta.url), "utf8"));
const directory = mkdtempSync(join(generated, "zip-bounds-"));
try {
  const btype = { stored: 0, fixed: 1, dynamic: 2 };
  for (const law of sample.inflate) {
    const expected = Buffer.from(law.text.repeat(law.repeat), "utf8");
    const options = law.mode === "stored"
      ? { level: 0 }
      : { level: 6, strategy: law.mode === "fixed" ? constants.Z_FIXED : constants.Z_DEFAULT_STRATEGY };
    const source = deflateRawSync(expected, options);
    assert.deepEqual(inflateRawSync(source), expected);
    assert.equal((source[0] >> 1) & 3, btype[law.mode]);
    const file = join(directory, law.id + ".deflate");
    writeFileSync(file, source);
    const exact = spawnSync(decoder, [file, String(expected.length)]);
    assert.equal(exact.status, 0, exact.stderr.toString());
    assert.deepEqual(exact.stdout, expected);
    const suffixed = Buffer.concat([source, Buffer.from([0])]);
    assert.deepEqual(inflateRawSync(suffixed, { info: true }).buffer, expected);
    assert.equal(inflateRawSync(suffixed, { info: true }).engine.bytesWritten, source.length);
    writeFileSync(file, suffixed);
    const trailing = spawnSync(decoder, [file, String(expected.length)]);
    assert.equal(trailing.status, 2, trailing.stderr.toString());
    assert.equal(trailing.stdout.length, 0);
    assert.match(trailing.stderr.toString(), /trailing bytes after final DEFLATE block/);
    writeFileSync(file, source);
    if (expected.length > 0) {
      const limited = spawnSync(decoder, [file, String(expected.length - 1)]);
      assert.equal(limited.status, 2, limited.stderr.toString());
      assert.equal(limited.stdout.length, 0);
      assert.match(limited.stderr.toString(), /output exceeds its byte limit/);
    }
    if (law.cancelAt !== undefined) {
      const cancelled = spawnSync(decoder, [file, String(expected.length), String(law.cancelAt)]);
      assert.equal(cancelled.status, 2, cancelled.stderr.toString());
      assert.equal(cancelled.stdout.length, 0);
      assert.match(cancelled.stderr.toString(), /DEFLATE decoding cancelled/);
      const expanded = Number(cancelled.stderr.toString().match(/Stopped at (\d+) bytes/)[1]);
      assert.ok(expanded >= law.cancelAt && expanded < expected.length, `cancelled after ${expanded} of ${expected.length} bytes`);
      console.log("The production decoder cancelled at", expanded, "of", expected.length, "bytes");
    }
    console.log(law.id, "reference bytes agree at", expected.length);
  }
  const input = Object.fromEntries(sample.expandedBudget.members.map(([name, text]) => [name, Buffer.from(text)]));
  const reopened = unzipSync(zipSync(input));
  assert.deepEqual(Object.keys(reopened), Object.keys(input));
  assert.equal(Object.values(reopened).reduce((sum, member) => sum + member.byteLength, 0), sample.expandedBudget.expandedBytes);
  assert.equal(Object.keys(reopened).length, sample.expandedBudget.entryCount);
} finally {
  rmSync(directory, { force: true, recursive: true });
}

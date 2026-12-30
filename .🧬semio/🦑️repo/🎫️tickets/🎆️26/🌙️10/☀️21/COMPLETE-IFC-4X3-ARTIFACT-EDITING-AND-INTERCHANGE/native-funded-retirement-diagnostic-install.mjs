/** 🛠️ Installs the reviewed private funded-retirement diagnostic under the caller’s existing repo claim. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chmod, lstat, mkdtemp, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const mode = process.argv[2] ?? "--check";
assert.ok(mode === "--check" || mode === "--apply");
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");
const transform = await readFile(new URL("./native-funded-retirement-diagnostic-transform.mjs", import.meta.url), "utf8");
assert.equal(sha256(transform), "e59d8bc034253fc289a1e31edaf221e321fc0e62afb0e867b16a9937579c8a93");
const boundary = "console.log(JSON.stringify({version:1,mode:";
assert.equal(transform.split(boundary).length, 2);
const program = transform.slice(0, transform.indexOf(boundary)) + "\nexport {path,expectedPreimage,output};\n";
const { path, expectedPreimage, output } = await import("data:text/javascript;base64," + Buffer.from(program).toString("base64"));
const expectedPostimage = "5aa8548802bf837a0b2699abd62b65a97cb02ea17b23d3a87467a6d2b1bbb570";
assert.equal(sha256(output), expectedPostimage);
const target = resolve(path);
const info = await lstat(target);
assert.ok(info.isFile() && target.length <= 256);
assert.equal(await realpath(target), target);
assert.equal(sha256(await readFile(target)), expectedPreimage);

if (mode === "--apply") {
  const scratch = await mkdtemp(join(import.meta.dirname, "🗑️generated/native-diag-"));
  try {
    const staged = join(scratch, "owner.ts");
    await writeFile(staged, output, { flag: "wx" });
    await chmod(staged, info.mode & 0o777);
    assert.equal(await realpath(target), target);
    assert.equal(sha256(await readFile(target)), expectedPreimage);
    await rename(staged, target);
    assert.equal(sha256(await readFile(target)), expectedPostimage);
  } finally { await rm(scratch, { recursive: true, force: true }); }
}
console.log(JSON.stringify({ mode, path, preimage: expectedPreimage, postimage: expectedPostimage }));

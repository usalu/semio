import assert from "node:assert/strict";
import { mkdtemp, realpath, utimes, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  ArtifactWindowsRelativeFactsChangedErrorV1,
  withArtifactRelativeDirectoryV1,
} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";

assert.equal(process.platform, "win32");
const scratch = fileURLToPath(new URL("./🗑️generated/graph-facts-", import.meta.url));
const root = await realpath(await mkdtemp(scratch));
const child = join(root, "peer-entry");
const time = new Date(Date.UTC(2025, 0, 1));
const observe = body => withArtifactRelativeDirectoryV1(root, () => {}, body);
let refused;
try {
  await observe(async directory => {
    assert.deepEqual(await directory.names(), []);
    await writeFile(child, "independent peer content");
    await utimes(root, time, time);
    await directory.names();
  });
} catch (error) {
  refused = error;
}
assert.ok(refused instanceof ArtifactWindowsRelativeFactsChangedErrorV1);
assert.equal(refused.kind, "directory");
assert.equal(refused.directory, root);
const fields = refused.differences.map(change => change.field);
assert.ok(fields.includes("mtimeNs"));
assert.ok(fields.every(field => field === "mtimeNs" || field === "ctimeNs"));
assert.deepEqual(await observe(directory => directory.names()), ["peer-entry"]);
console.log(JSON.stringify({ kind: refused.kind, fields, freshNames: ["peer-entry"] }));

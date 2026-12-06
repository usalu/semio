import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const { stageArtifacts } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"));
const source = join(workspace, ".cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin");
const marker = JSON.parse(await readFile(join(source, ".semio-artifact.json"), "utf8")) as { owner: string; files: string[] };
const executable = "semio-plugin-describe";
const receipt = "compilation/receipt.json";
const index = "compilation/index.json";
const files = [executable, receipt, index, ...marker.files.filter(name => ![executable, receipt, index].includes(name))];
assert.equal(new Set(files).size, 4029);
const hash = async (path: string) => {
 const digest = createHash("sha256");
 for await (const chunk of createReadStream(path)) digest.update(chunk);
 return digest.digest("hex");
};
assert.equal(await hash(join(source, executable)), "ed7d2b65783aaca073badfee9b87c83b561bd86701fd6a36b7f9eff4f1ad652d");
assert.equal(await hash(join(source, receipt)), "23c36dc1878de546b2bdca8fe1da371e51a2f95c070ac35f2b49079ef6a55b11");
assert.equal(await hash(join(source, index)), "391eb2f17330b325405204cf4ea6fcd536abb57d9d363a83c5bf7d2e4cd06b9b");
const claims = JSON.parse(await readFile(join(source, index), "utf8")) as { files: Array<{path: string; sha256: string}> };
const root = await mkdtemp(join(import.meta.dir, "🗑️generated", "ps-"));
const output = join(root, "p");
try {
 assert.ok(files.every(name => join(root, ".stage-xxxxxxxx.previous", name).length <= 256));
 const started = Date.now();
 await stageArtifacts(output, marker.owner, new Map(files.map(name => [name, join(source, name)])), { leaseDirectory: root });
 const staged = JSON.parse(await readFile(join(output, ".semio-artifact.json"), "utf8"));
 assert.deepEqual(staged, marker);
 for (const name of [executable, receipt, index]) assert.equal(await hash(join(output, name)), await hash(join(source, name)));
 const blobs = new Map(claims.files.map(row => [row.path, row.sha256]));
 for (const [path, digest] of blobs) assert.equal(await hash(join(output, "compilation", path)), digest);
 console.log(JSON.stringify({ result: "pass", files: files.length, blobDigests: blobs.size, elapsedMs: Date.now() - started }));
} finally {
 await rm(root, { recursive: true, force: true });
}

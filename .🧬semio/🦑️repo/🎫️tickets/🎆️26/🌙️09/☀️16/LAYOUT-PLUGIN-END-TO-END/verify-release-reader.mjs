import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

const [previousGeneration, capturedRoot, readerPath, expectedReaderSha, expectedReleaseSha] = process.argv.slice(2);
assert.match(previousGeneration, /^[0-9a-f]{64}$/);
assert.match(expectedReaderSha, /^[0-9a-f]{64}$/);
assert.match(expectedReleaseSha, /^[0-9a-f]{64}$/);

async function digest(path) {
  const sha = createHash("sha256");
  for await (const chunk of createReadStream(path)) sha.update(chunk);
  return sha.digest("hex");
}

const store = join(homedir(), ".local/share/semio/repo");
const [current, dispatch] = await Promise.all(
  ["current.json", "dispatch-native.json"].map(async (name) =>
    JSON.parse(await readFile(join(store, name), "utf8"))
  )
);
assert.equal(current.version, 1);
assert.equal(dispatch.version, 1);
assert.equal(current.mode, "release");
assert.match(current.generation, /^[0-9a-f]{64}$/);
assert.notEqual(current.generation, previousGeneration, "The release install has not switched generations");
assert.match(dispatch.generation, /^[0-9a-f]{64}$/);
assert.match(dispatch.digest, /^[0-9a-f]{64}$/);
const installed = join(store, "g", current.generation, "repo");
const reader = join(capturedRoot, readerPath);
const pair = JSON.parse(await readFile(join(store, "g", current.generation, "pair.json"), "utf8"));
const [installedDigest, readerSha, publishedDigest, launcherDigest] = await Promise.all([
  digest(installed),
  digest(reader),
  digest(current.source),
  digest(join(homedir(), ".local/bin/repo")),
]);
assert.equal(installedDigest, expectedReleaseSha);
assert.equal(installedDigest, pair.frontend);
assert.equal(launcherDigest, dispatch.digest);
assert.equal(publishedDigest, installedDigest);
assert.equal(readerSha, expectedReaderSha);
console.log(JSON.stringify({ generation: current.generation, installedDigest, readerSha, capturedRoot, launcherGeneration: dispatch.generation }));

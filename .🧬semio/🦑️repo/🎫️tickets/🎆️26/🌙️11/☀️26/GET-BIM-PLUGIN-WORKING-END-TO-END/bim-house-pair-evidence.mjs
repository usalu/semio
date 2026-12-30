import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, open, readFile, writeFile } from "node:fs/promises";
import { basename, isAbsolute } from "node:path";

const digest = /^[a-f0-9]{64}$/u;
const artifactLimit = 64 * 1024 * 1024;
const logLimit = 4 * 1024 * 1024;
const sameFile = (left, right) => left.ino === right.ino && left.dev === right.dev
  && left.size === right.size && left.mtimeMs === right.mtimeMs && left.ctimeMs === right.ctimeMs;

async function hashExport(path, signal) {
  const before = await lstat(path);
  assert.ok(before.isFile() && before.size > 0 && before.size <= artifactLimit, "Invalid paired House export: " + path);
  const handle = await open(path, "r");
  try {
    assert.ok(sameFile(before, await handle.stat()), "Paired House export moved: " + path);
    const hash = createHash("sha256");
    let bytes = 0;
    for await (const chunk of handle.createReadStream({ autoClose: false, signal })) {
      bytes += chunk.length;
      assert.ok(bytes <= artifactLimit, "Paired House export exceeds capture limit: " + path);
      hash.update(chunk);
    }
    assert.ok(bytes === before.size && sameFile(before, await handle.stat()) && sameFile(before, await lstat(path)),
      "Paired House export changed while hashing: " + path);
    return hash.digest("hex");
  } finally {
    await handle.close();
  }
}

async function parsedPair(path) {
  const info = await lstat(path);
  assert.ok(info.isFile() && info.size > 0 && info.size <= logLimit, "Invalid paired House oracle log");
  const reports = [];
  for (const line of (await readFile(path, "utf8")).split("\n")) {
    if (!line.trimStart().startsWith("{")) continue;
    let row;
    try { row = JSON.parse(line); } catch { continue; }
    if (row && Object.hasOwn(row, "pairedHouseIssues")) reports.push(row);
  }
  assert.equal(reports.length, 1, "Expected exactly one paired House oracle report");
  const { pairedHouseIssues, artifactSha256 } = reports[0];
  assert.ok(Array.isArray(pairedHouseIssues) && pairedHouseIssues.length > 0
    && artifactSha256 && Object.keys(artifactSha256).sort().join() === "bcf,ifc"
    && digest.test(artifactSha256.bcf) && digest.test(artifactSha256.ifc), "Invalid paired House oracle report");
  return artifactSha256;
}

/** 🪪 Records the exact House exports parsed together by the independent IFC and BCF oracle. */
export async function recordHousePairV1(paths, metadata, runOracle, recheck, signal) {
  signal?.throwIfAborted();
  const { sourceCut, sourceRoot, componentSha256, provenanceSha256, publicationSha256 } = metadata;
  assert.ok((sourceCut === null || digest.test(sourceCut)) && isAbsolute(sourceRoot)
    && [componentSha256, provenanceSha256, publicationSha256].every(value => digest.test(value)),
  "Invalid paired House publication evidence");
  const capture = async () => {
    const [bcf, ifc] = await Promise.all([hashExport(paths.bcf, signal), hashExport(paths.ifc, signal)]);
    return { bcf, ifc };
  };
  const expected = await capture();
  signal?.throwIfAborted();
  await runOracle();
  signal?.throwIfAborted();
  assert.deepEqual(await parsedPair(paths.log), expected, "House oracle consumed different export bytes");
  assert.deepEqual(await capture(), expected, "House exports changed during paired validation");
  await recheck();
  signal?.throwIfAborted();
  const artifacts = { bcf: { file: basename(paths.bcf), sha256: expected.bcf },
    ifc: { file: basename(paths.ifc), sha256: expected.ifc } };
  const result = { version: 1, sourceCut, sourceRoot, componentSha256, provenanceSha256, publicationSha256, artifacts };
  await writeFile(paths.output, JSON.stringify(result, null, 2) + "\n", { flag: "wx" });
  return result;
}

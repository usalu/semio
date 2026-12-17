import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { isAbsolute } from "node:path";

const apply = process.argv[2] === "--apply";
assert(process.argv.length === 2 || (apply && process.argv.length === 3));
const patch = readFileSync(new URL("./wet-cure-combined.patch", import.meta.url), "utf8");
const anchors = JSON.parse(readFileSync(new URL("./wet-cure-combined-anchors.json", import.meta.url), "utf8"));
const sha256 = (text) => createHash("sha256").update(text).digest("hex");
assert.equal(sha256(patch), anchors.patchSha256, "the patch changed after its anchors were recorded");

const sources = new Map(anchors.sources.map(({ path, sha256 }) => [path, sha256]));
const sections = patch.split(/^={67}\n/gm).filter(Boolean);
assert.equal(sections.length, sources.size);

function patchFile(section) {
  const [before, after, ...lines] = section.replace(/\n$/, "").split("\n");
  assert(before.startsWith("--- a/") && after.startsWith("+++ b/"), "expected a file edit");
  const path = before.slice(6).trimEnd();
  assert.equal(after.slice(6).trimEnd(), path, "file moves and creations need a separate edit");
  assert(!isAbsolute(path) && !path.split("/").includes("..") && sources.has(path), path);
  const original = readFileSync(path, "utf8");
  assert.equal(sha256(original), sources.get(path), `changed source ${path}`);

  const source = original.split("\n");
  const output = [];
  let cursor = 0;
  for (let index = 0; index < lines.length;) {
    const header = lines[index++].match(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/);
    assert(header, `invalid hunk in ${path}`);
    const removed = Number(header[2] ?? 1);
    const added = Number(header[4] ?? 1);
    const start = Number(header[1]) - (removed ? 1 : 0);
    assert(start >= cursor && start <= source.length, path);
    output.push(...source.slice(cursor, start));
    cursor = start;
    let consumed = 0;
    let written = 0;
    while (consumed < removed || written < added) {
      const line = lines[index++];
      assert(line && " +-".includes(line[0]), `invalid patch line in ${path}`);
      if (line[0] !== "+") {
        assert.equal(line.slice(1), source[cursor++], `changed hunk content in ${path}`);
        consumed += 1;
      }
      if (line[0] !== "-") {
        output.push(line.slice(1));
        written += 1;
      }
    }
    assert.equal(consumed, removed, path);
    assert.equal(written, added, path);
  }
  output.push(...source.slice(cursor));
  return { path, original, updated: output.join("\n") };
}

const edits = sections.map(patchFile);
assert.equal(new Set(edits.map(({ path }) => path)).size, sources.size);
if (apply) {
  for (const { path, original } of edits) {
    assert.equal(readFileSync(path, "utf8"), original, `changed source ${path}`);
  }
  for (const { path, original, updated } of edits) {
    assert.equal(readFileSync(path, "utf8"), original, `changed source ${path}`);
    writeFileSync(path, updated);
  }
}
console.log(`${apply ? "Applied" : "Verified"} ${edits.length} anchored wet-cure source edits`);

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { editedDocuments, matchesEditedDocument } from "./retained.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const vectors = JSON.parse(readFileSync(join(here, "retained-vectors.json")));
const edited = editedDocuments(vectors.before, vectors.after);
assert.deepEqual(edited.map(([key]) => key), ["edited"]);
for (const bytes of [vectors.download, vectors.sameSizeWrong]) assert.equal(matchesEditedDocument(edited, bytes), Buffer.from(edited[0][1]).equals(Buffer.from(bytes)));
assert.equal(matchesEditedDocument(edited, vectors.download), true);
assert.equal(matchesEditedDocument(edited, vectors.sameSizeWrong), false);
const temp = mkdtempSync(join(here, "gate-test-"));
try {
  const bin = join(temp, "bin"); mkdirSync(bin);
  writeFileSync(join(bin, "repo"), '#!/bin/sh\ncase "$*" in *"$FAIL_SCRIPT"*) [ -z "$FAIL_SCRIPT" ] || exit 17;; esac\nexit 0\n', { mode: 0o755 });
  writeFileSync(join(bin, "perl"), '#!/bin/sh\nshift 3\nexec "$@"\n', { mode: 0o755 });
  for (const [fail, expected] of [["", 0], ["typed-entry.mjs", 1]]) {
    const out = join(temp, fail ? "failed" : "passed");
    const result = spawnSync("sh", [join(here, "gate-1228.sh"), "http://example.test/", out], { encoding: "utf8", env: { ...process.env, PATH: bin + ":" + process.env.PATH, FIRST: "first", SECOND: "second", FAIL_SCRIPT: fail } });
    assert.equal(result.status, expected, result.stderr + result.stdout);
    assert.equal(readdirSync(out).length, 12);
    assert.match(result.stdout, fail ? /typed exit 17/ : /done: 0 failed/);
    if (fail) assert.match(result.stdout, /done: 1 failed/);
  }
  console.log("PASS: byte vectors and gate success/failure; all 12 scenarios run");
} finally { rmSync(temp, { recursive: true, force: true }); }

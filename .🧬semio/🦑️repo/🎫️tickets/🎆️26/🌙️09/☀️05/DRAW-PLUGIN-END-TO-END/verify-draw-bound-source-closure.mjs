import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
const { componentSourcesV1, componentSourceVerdictV1 } = await import(pathToFileURL(resolve(path)));
const law = JSON.parse(readFileSync(new URL("./draw-bound-source-closure.json", import.meta.url), "utf8"));
const digest = value => value == null ? null : createHash("sha256").update(value).digest("hex");
const bound = componentSourcesV1(Object.entries(law.recorded).map(([name, value]) => [name, digest(value)]));
for (const row of law.cases) {
  const verdict = componentSourceVerdictV1(bound.sourceTreeDigest, bound, name => digest(row.files[name]));
  assert.equal(verdict.kind, row.changed.length ? "stale" : "current", row.name);
  assert.deepEqual(verdict.changed?.map(item => item.path) ?? [], row.changed, row.name);
}
console.log("Component source verdict confirmed all Draw release source-closure cases");

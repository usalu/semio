import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
const job = { name:"thumbnail", script:"thumbnail-journey.ts", args:["en","de"] };
const { reference, cases } = JSON.parse(readFileSync(new URL("./sealed-thumbnail-evidence.json", import.meta.url), "utf8"));
for (const [name, path, value, pass] of cases) test(name, () => {
  const report = structuredClone(reference);
  if (path.length) path.slice(0, -1).reduce((parent, key) => parent[key], report)[path.at(-1)] = value;
  assert.equal(validateJobEvidence(job, report).pass, pass);
});

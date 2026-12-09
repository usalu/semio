import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
const root = "/Users/ueli/Documents/semio";
const lib = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/";
const { canonicalTestAggregateProblemsV1 } = await import(pathToFileURL(join(root, lib, "📦️artifacts/📝️derived-config/🟦️.ts")).href);
const { canonicalTestAggregatePolicyV1: policy } = await import(pathToFileURL(join(root, lib, "🗂️suites/🧮️aggregate/🟦️.ts")).href);
const files = [policy.manifest, policy.cacheTable, policy.buildTable];
const project = JSON.parse(readFileSync(join(root, files[0]), "utf8"));
const routed = Object.keys(project.targets).filter((n) => n !== "test" && project.targets[n].executor === "repo:script" && /^repo .* test /.test(project.targets[n].options?.command ?? "")).sort()[0];
const mutate = (f, fn) => { const p = JSON.parse(f[0]); fn(p); f[0] = JSON.stringify(p, null, 2) + "\n"; return f; };
const cases = [
  { id: "valid", edit: { kind: "none" }, apply: (f) => f },
  { id: "stale-dependencies", edit: { kind: "empty-dependencies" }, apply: (f) => mutate(f, (p) => { p.targets[policy.target].dependsOn = []; }) },
  { id: "wrong-owner", edit: { kind: "rename-owner", value: "other" }, apply: (f) => mutate(f, (p) => { p.name = "other"; }) },
  { id: "missing-contracts", edit: { kind: "drop-target", value: "test-contracts" }, apply: (f) => mutate(f, (p) => { delete p.targets["test-contracts"]; }) },
  { id: "missing-target-route", edit: { kind: "drop-target", value: routed }, apply: (f) => mutate(f, (p) => { delete p.targets[routed]; }) },
  { id: "not-json", edit: { kind: "replace-manifest", value: "not json" }, apply: (f) => { f[0] = "not json"; return f; } },
  { id: "missing-file", edit: { kind: "remove-manifest" }, apply: (f) => { f[0] = null; return f; } },
];
const out = [];
for (const c of cases) {
  const temp = mkdtempSync(join(tmpdir(), "agg-"));
  try {
    const contents = c.apply(files.map((p) => readFileSync(join(root, p), "utf8")));
    files.forEach((p, i) => { if (contents[i] === null) return; mkdirSync(dirname(join(temp, p)), { recursive: true }); writeFileSync(join(temp, p), contents[i]); });
    out.push({ id: c.id, edit: c.edit, problems: canonicalTestAggregateProblemsV1(temp).map((problem) => problem.replaceAll(temp, "<ROOT>")) });
  } finally { rmSync(temp, { recursive: true, force: true }); }
}
writeFileSync(process.argv[2], JSON.stringify({ files, cases: out }, null, 1) + "\n");
console.log(out.map((o) => o.id + ": " + JSON.stringify(o.problems)).join("\n"));

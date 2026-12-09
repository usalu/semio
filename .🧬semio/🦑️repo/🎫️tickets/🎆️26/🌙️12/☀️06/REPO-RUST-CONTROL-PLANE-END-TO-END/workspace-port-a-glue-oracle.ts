import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
const root = "/Users/ueli/Documents/semio";
const lib = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const { dependabotProblems } = await import(join(lib, "⚡️caching/📦️artifacts/📝️derived-config/🟦️.ts"));
const { policyListTopLevelSubsetDirs } = await import(join(lib, "⚖️laws/🧩️plugin-consistency/🪆️subset-conformance/🟦️.ts"));
const inputs = JSON.parse(readFileSync(new URL("./workspace-port-a-config-inputs.json", import.meta.url), "utf8"));
const tree = (files: string[], extra: Record<string, string> = {}) => {
  const temp = mkdtempSync(join(tmpdir(), "oracle-"));
  for (const file of files) { mkdirSync(dirname(join(temp, file)), { recursive: true }); writeFileSync(join(temp, file), extra[file] ?? ""); }
  return temp;
};
const dependabot = inputs.dependabot.map((row: any) => {
  const temp = tree(row.files, { ".github/dependabot.yml": row.yaml, "go.work": row.go });
  mkdirSync(join(temp, ".github"), { recursive: true });
  writeFileSync(join(temp, ".github/dependabot.yml"), row.yaml);
  writeFileSync(join(temp, "go.work"), row.go);
  try { return { ...row, problems: dependabotProblems(temp) }; } finally { rmSync(temp, { recursive: true, force: true }); }
});
const temp = tree(inputs.glue.files);
const subsets = policyListTopLevelSubsetDirs(temp);
rmSync(temp, { recursive: true, force: true });
writeFileSync(process.argv[2], JSON.stringify({ dependabot, subsets }, null, 1) + "\n");
console.log(JSON.stringify(dependabot.map((r: any) => [r.id, r.problems])), JSON.stringify(subsets));

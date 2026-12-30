/** 🧰️ Exercises the Pages transaction with a production inventory and a disposable destination. */
import { strict as assert } from "node:assert";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const source = process.argv[2];
if (!source || resolve(source) !== source) throw Error("An absolute Pages source path is required");
const [{ stageNormsPagesV1 }, { requireNormsSiteV1 }, { repositoryLeaseDirectoryV1 }] = await Promise.all([
  import(join(workspace, "🏢️semio-tech/📕️norms/🔨️modules/🚚️pages/🟦️.ts")),
  import(join(workspace, "🏢️semio-tech/📕️norms/🔨️modules/🔍️site-check/🟦️.ts")),
  import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts")),
]);

const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "p-"));
const target = join(root, "site");
const gitMarker = join(".git", "rehearsal");
const preserved = new Map<string, Buffer>([
  ["CNAME", readFileSync(join(source, "CNAME"))],
  ["site.json", readFileSync(join(source, "site.json"))],
  ["README.md", Buffer.from("preserved operator file\n")],
  [gitMarker, Buffer.from("disposable checkout marker\n")],
]);

try {
  mkdirSync(join(target, ".git"), { recursive: true });
  for (const [file, contents] of preserved) writeFileSync(join(target, file), contents);
  writeFileSync(join(target, ".site-files"), "");
  await stageNormsPagesV1(source, target, { leaseDirectory: repositoryLeaseDirectoryV1(workspace) });
  requireNormsSiteV1(target);
  const inventory = (directory: string) => readFileSync(join(directory, ".site-files"), "utf8").trimEnd().split("\n").sort();
  const staged = inventory(target);
  assert.deepEqual(staged, inventory(source));
  for (const [file, contents] of preserved) assert.deepEqual(readFileSync(join(target, file)), contents);
  console.log(`Production file staging rehearsal passed for ${staged.length} files`);
} finally {
  rmSync(root, { recursive: true, force: true });
}

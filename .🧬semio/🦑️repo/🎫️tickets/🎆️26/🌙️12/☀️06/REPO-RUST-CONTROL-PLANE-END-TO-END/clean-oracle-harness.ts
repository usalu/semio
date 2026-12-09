/** 🧪️ Oracle harness of the Rust workspace cleaner: materialises every fixture case in a scratch directory, runs the TypeScript implementation on it (dry run) and writes its plan back as `expected`. Run: bun clean-oracle-harness.ts <fixture.json> <scratch-dir> */
import { execFileSync } from "node:child_process";
import { closeSync, mkdirSync, openSync, readFileSync, rmSync, symlinkSync, utimesSync, writeFileSync, ftruncateSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const repo = resolve(import.meta.dirname, "../../../../../../..");
const library = join(repo, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const [fixturePath, scratch] = [process.argv[2]!, resolve(process.argv[3]!)];
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const cleanup = join(library, "🧼️workspace-cleanup");
const { runWorkspaceClean } = await import(join(cleanup, "🗑️removal/🟦️.ts"));
const { cleanCollectEmptyFolderRemovals } = await import(join(cleanup, "🔍️empty-folders/🟦️.ts"));
const { cleanCollectMarkerOnlyFolderRemovals } = await import(join(cleanup, "🔍️marker-only-folders/🟦️.ts"));
const { cleanProjectRemovals, cleanProtectedPrefixes, CLEAN_PROTECTION_VIEW } = await import(join(cleanup, "🛡️protection/🟦️.ts"));

const { readWorkspaceCleanupEntryV1 } = await import(join(cleanup, "🎮️command/🟦️.ts"));
const { ACTIVE_SEMIO_TECH_BUILD } = await import(join(library, "🏃️process/📋️process-table/🟦️.ts"));
const { cleanIsWindowsIllegalName, cleanSelectHugeRustIncremental } = await import(join(cleanup, "🛡️protection/🟦️.ts"));
for (const row of fixture.entries) {
  try { const entry = readWorkspaceCleanupEntryV1(row.segments); row.expected = { mode: entry.mode, dry: entry.dry, arguments: [...entry.arguments] }; } catch { row.expected = { error: true }; }
}
for (const row of fixture.activeBuilds) row.expected = ACTIVE_SEMIO_TECH_BUILD.test(row.command);
for (const row of fixture.windowsNames) row.expected = cleanIsWindowsIllegalName(row.name);
for (const row of fixture.incremental) row.expected = [...cleanSelectHugeRustIncremental({ path: row.path, crates: row.crates }, row.max)];
const sort = (rows: unknown[][]) => rows.sort((a, b) => JSON.stringify(a) < JSON.stringify(b) ? -1 : 1);
for (const entry of fixture.cases) {
  const root = join(scratch, entry.id);
  rmSync(root, { recursive: true, force: true });
  mkdirSync(root, { recursive: true });
  const now = Date.now() / 1000;
  for (const directory of entry.dirs ?? []) mkdirSync(join(root, directory), { recursive: true });
  for (const file of entry.files ?? []) {
    const path = join(root, file.path);
    mkdirSync(dirname(path), { recursive: true });
    if (file.text !== undefined) writeFileSync(path, file.text);
    else if (file.sparse) { const fd = openSync(path, "w"); ftruncateSync(fd, file.size); closeSync(fd); }
    else writeFileSync(path, Buffer.alloc(file.size ?? 0, 97));
    const when = now - (file.ageSeconds ?? 86_400);
    utimesSync(path, when, when);
  }
  execFileSync("git", ["init", "-q"], { cwd: root });
  for (const path of entry.tracked ?? []) execFileSync("git", ["add", "-f", "--", path], { cwd: root });
  let removals: unknown[][] = [];
  const blocked: string[] = [];
  if (entry.mode === "workspace") {
    const report = runWorkspaceClean(root, true);
    removals = report.removals.map((row: any) => [row.kind, row.path, row.bytes]);
    blocked.push(...report.skippedProtected);
  } else {
    const prefixes = cleanProtectedPrefixes(root);
    const pending = entry.mode === "empty-folders" ? cleanCollectEmptyFolderRemovals(root, prefixes) : cleanCollectMarkerOnlyFolderRemovals(root, prefixes);
    removals = cleanProjectRemovals(root, pending, prefixes, CLEAN_PROTECTION_VIEW, (path: string) => blocked.push(path)).map((row: any) => [row.kind, row.path, row.bytes]);
  }
  entry.expected = { removals: sort(removals), protected: [...new Set(blocked.map((path) => path.startsWith(root) ? path.slice(root.length + 1) : path))].sort() };
}
writeFileSync(fixturePath, JSON.stringify(fixture, null, 1) + "\n");
console.log(fixture.cases.map((entry: any) => `${entry.id}: ${entry.expected.removals.length} removals, ${entry.expected.protected.length} protected`).join("\n"));

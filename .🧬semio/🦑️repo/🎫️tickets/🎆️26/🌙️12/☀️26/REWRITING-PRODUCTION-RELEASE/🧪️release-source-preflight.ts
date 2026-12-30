/** 🔍️ Checks the source files of the selected Rewriting distribution and native site routes before graph planning. */
import { readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = realpathSync(process.cwd());
const sourceRoot = realpathSync(process.argv[2] ?? workspace);
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const load = (file: string) => import(pathToFileURL(join(workspace, library, file)).href);
const [moduleCut, cargo] = await Promise.all([
  load("🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts"),
  load("⚡️caching/🦀️cargo/🎯️need/🟦️.ts"),
]);

const entries = [
  `${library}/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts`,
  "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts",
  `${os}/🧑‍💻dev/🚚️distribution/📜️script.ts`,
  `${os}/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts`,
  `${library}/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts`,
  `${os}/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts`,
  `${os}/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts`,
  `${os}/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts`,
];
const renderer = `${os}/📺️renderer/🧑‍🎨engine`;
const directories = [renderer];
while (directories.length > 0) {
  const directory = directories.pop()!;
  for (const entry of readdirSync(join(sourceRoot, directory), { withFileTypes: true })) {
    const file = join(directory, entry.name);
    if (entry.isDirectory() && !["🧪️tests", "🧪️testing", "node_modules", ".cache"].includes(entry.name)) directories.push(file);
    if (entry.isFile() && /\.[cm]?[jt]sx?$/u.test(entry.name) && !/\.(?:test|spec|d)\.[cm]?[jt]sx?$/u.test(entry.name)) entries.push(file);
  }
}
const visited = new Set<string>();
const missing: { importer?: string; target: string }[] = [];
const isFile = (file: string): boolean => {
  try {
    return statSync(resolve(sourceRoot, file)).isFile();
  } catch {
    return false;
  }
};

while (entries.length > 0) {
  const importer = entries.pop()!;
  if (visited.has(importer)) continue;
  visited.add(importer);
  if (!isFile(importer)) {
    missing.push({ target: importer });
    continue;
  }
  const contents = readFileSync(join(sourceRoot, importer), "utf8");
  for (const specifier of moduleCut.relativeSpecifiersOfSourceV1(contents) as string[]) {
    const target = relative(sourceRoot, resolve(sourceRoot, dirname(importer), specifier.split(/[?#]/u, 1)[0]!));
    const withinSource = !isAbsolute(target) && target !== ".." && !target.startsWith(".." + sep);
    const candidates = [target, ...[".ts", ".tsx", ".js", ".mjs"].map(ext => target + ext), join(target, "index.ts")];
    const found = withinSource ? candidates.find(isFile) : undefined;
    if (found === undefined) missing.push({ importer, target });
    else if (/\.[cm]?[jt]sx?$/u.test(found)) entries.push(found);
  }
  if (missing.length >= 32) break;
}

const files = moduleCut.moduleFilesOfCutV1(sourceRoot);
const moduleGaps = moduleCut.unresolvedImportsOfCutV1(sourceRoot, files);
const cargoGaps = cargo.cargoMissingMembersV1(sourceRoot);
console.log(JSON.stringify({ sourceRoot, selectedFiles: visited.size, moduleFiles: files.length, missing, moduleGaps, cargoGaps }, null, 2));
if (missing.length || moduleGaps.length || cargoGaps.length) process.exitCode = 1;

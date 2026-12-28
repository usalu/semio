import { readFile } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [logPath, recordedRoot, observedRoot = process.cwd()] = process.argv.slice(2);
if (!logPath || !recordedRoot) throw Error("Supply a Cargo log and its exact source root.");

type CargoArtifact = {
  package_id: string;
  features: string[];
  target: { name: string; src_path: string; kind: string[] };
};

const roots = new Map<string, CargoArtifact>();
const lines = (await readFile(logPath, "utf8")).split(String.fromCharCode(10));
for (const line of lines) {
  if (!line.startsWith('{"reason":"compiler-artifact"')) continue;
  const unit = JSON.parse(line) as CargoArtifact;
  if (!unit.package_id.startsWith("path+file:")) continue;
  const path = relative(recordedRoot, unit.target.src_path);
  if (!path || isAbsolute(path) || path === ".." || path.startsWith(".." + sep)) continue;
  roots.set(JSON.stringify([path, unit.features]), unit);
}
if (!roots.size) throw Error("No matching workspace Cargo source roots in the observed log.");

const platform = [
  "unix", 'target_family="unix"', 'target_vendor="apple"', 'target_os="macos"',
  'target_arch="aarch64"', 'target_pointer_width="64"', 'target_endian="little"',
  'target_env=""', 'panic="unwind"',
];
const cache = new Map<string, Promise<Uint8Array | null>>();
function read(path: string) {
  const prior = cache.get(path);
  if (prior) return prior;
  const pending = readFile(path).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return null;
    throw error;
  });
  cache.set(path, pending);
  return pending;
}
const results = [];
const errors = [];
for (const [key, unit] of roots) {
  const [path] = JSON.parse(key) as [string];
  const cfg = [...platform, ...unit.features.map((feature) => "feature=" + JSON.stringify(feature))];
  try {
    const files = await readRustSourceClosureV1([resolve(observedRoot, path)], observedRoot, cfg, read, undefined, undefined, false);
    const counts = rustSourceCountsV1(files);
    results.push({ name: unit.target.name, path, ...counts });
  } catch (error) {
    errors.push({ name: unit.target.name, path, detail: String(error).split(String.fromCharCode(10), 1)[0] });
  }
}
console.log(JSON.stringify({ cases: roots.size, readable: results.length, errors }));

import path from "node:path";
import { BUNDLES, TREES } from "./release.mjs";

const trees = new Set([BUNDLES, ...TREES]);
const invalid = segment => !segment || segment === "." || segment === ".." || /[<>:"\\|?*\u0000-\u001f]/u.test(segment) || /[ .]$/u.test(segment) || /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(segment) || segment.length > 255 || new TextEncoder().encode(segment).length > 255;

export function selectedFiles(files) {
  const seen = new Set();
  return files.filter(name => {
    if (typeof name !== "string" || name.split("/").some(invalid)) throw new Error("Invalid asset path " + name);
    const alias = name.normalize("NFC").toLowerCase();
    if (seen.has(alias)) throw new Error("Invalid aliased asset path " + name);
    seen.add(alias);
    return path.posix.basename(name) !== ".semio-artifact.json";
  });
}

export function packagedPaths(files, { corePattern = /\.core\d*\.wasm$/u, coreSuffix = ".gz.bin" } = {}) {
  const staged = selectedFiles(files).map(name => corePattern.test(name) ? name + coreSuffix : name);
  if (staged.some(name => name.startsWith("assets/")) && staged.some(name => name.startsWith(BUNDLES + "/"))) throw new Error("Both Vite and historical bundle folders are present");
  const final = staged.map(name => { const [first, ...rest] = name.split("/"); const tree = first === "assets" ? BUNDLES : first; return rest.length && trees.has(tree) ? [tree + "." + "0".repeat(16), ...rest].join("/") : name; });
  return [...new Set([...staged, ...final, "storage-worker.js", "release.json", ".nojekyll"])];
}

export function assertPackagePaths(files, root, limit, flavor = path) {
  if (!flavor.isAbsolute(root)) throw new Error("Package root must be absolute");
  for (const name of files) {
    if (typeof name !== "string" || name.split("/").some(invalid)) throw new Error("Invalid asset path " + name);
    const target = flavor.join(root, ...name.split("/"));
    if (target.length > limit) throw new Error(`Package path exceeds ${limit} UTF-16 units (${target.length}): ${target}`);
  }
}

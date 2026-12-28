import { readFile, stat } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);

type Unit = {
  pkg_id: string;
  target: { src_path: string; name: string };
  platform: string | null;
  features: string[];
  profile: { debug_assertions?: boolean; panic?: string };
};
const [source, graph, graphSource, report] = process.argv.slice(2);
const root = resolve(source);
const graphRoot = resolve(graphSource);
const { units } = JSON.parse(await readFile(graph, "utf8")) as { units: Unit[] };
const hard = new Set(["process.source.unresolved-module", "process.source.missing-input", "process.source.ambiguous-mount"]);
const analysis = createRustSourceAnalysisV1();
const inspected = new Set<string>();
const diagnostics: Array<{ owner: string; key: string; values: Record<string, unknown> }> = [];
const counts = new Map<string, number>();
const inputs = new Map<string, { digest: string; owners: Set<string> }>();
const inside = (root: string, path: string) => {
  const local = relative(root, path);
  return local !== ".." && !local.startsWith(".." + sep) && !isAbsolute(local);
};

for (const unit of units) {
  if (!unit.pkg_id.startsWith("path+file:") || !inside(graphRoot, resolve(unit.target.src_path))) continue;
  const manifest = fileURLToPath(unit.pkg_id.slice(5).split("#", 1)[0]);
  if (!inside(graphRoot, manifest)) continue;
  const entry = relative(graphRoot, resolve(unit.target.src_path));
  const owner = unit.pkg_id.split("#")[1]?.split("@")[0] ?? unit.target.name;
  const wasm = unit.platform === "wasm32-wasip2";
  const hostOs = { darwin: "macos", win32: "windows", linux: "linux" }[process.platform as "darwin" | "win32" | "linux"];
  const hostArch = { arm64: "aarch64", x64: "x86_64" }[process.arch as "arm64" | "x64"];
  if (!wasm && (!hostOs || !hostArch)) throw Error("Unsupported host for this guest source replay");
  const platform = wasm ? "wasi" : hostOs;
  const family = wasm ? "wasm" : hostOs === "windows" ? "windows" : "unix";
  const vendor = platform === "macos" ? "apple" : platform === "windows" ? "pc" : "unknown";
  const environment = wasm ? "p2" : platform === "windows" ? "msvc" : platform === "linux" ? "gnu" : "";
  const cfg = [
    "target_endian=little", "target_vendor=" + vendor,
    "target_os=" + platform, "target_family=" + family, "target_arch=" + (wasm ? "wasm32" : hostArch),
    "target_env=" + environment, "target_pointer_width=" + (wasm ? "32" : "64"),
    "panic=" + (unit.profile.panic ?? "unwind"), ...(wasm ? [] : [family]),
    ...[8, 16, 32, 64, "ptr"].map(size => "target_has_atomic=" + size),
    ...(unit.profile.debug_assertions ? ["debug_assertions"] : []), ...unit.features.map(feature => "feature=" + feature),
  ].sort();
  const identity = JSON.stringify([manifest, entry, cfg]);
  if (inspected.has(identity)) continue;
  inspected.add(identity);
  try {
    const closure = await readRustSourceClosureV1([entry], root, cfg, async path => {
      if (!inside(root, path)) return null;
      try {
        const file = await stat(path);
        return file.isFile() && file.size <= 16_777_216 ? await readFile(path) : null;
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
      }
    }, { manifestDirectory: join(root, relative(graphRoot, manifest)), generated: () => undefined, compilerGenerated: () => undefined }, analysis, false);
    for (const file of closure) {
      const input = inputs.get(file.path);
      if (input === undefined) inputs.set(file.path, { digest: file.digest, owners: new Set([owner]) });
      else input.owners.add(owner);
    }
  } catch (error) {
    const fault = error as { key?: string; values?: Record<string, unknown> };
    const key = fault.key ?? "unclassified";
    counts.set(key, (counts.get(key) ?? 0) + 1);
    if (hard.has(key)) diagnostics.push({ owner, key, values: fault.values ?? {} });
  }
}
const result = { root, inspected: inspected.size, counts: Object.fromEntries(counts), missing: diagnostics };
if (report) {
  const files = Object.fromEntries([...inputs].sort(([left], [right]) => left.localeCompare(right)).map(([path, value]) => [path, { digest: value.digest, owners: [...value.owners].sort() }]));
  await Bun.write(report, JSON.stringify({ ...result, files }, null, 2) + "\n");
}
console.log(JSON.stringify({ root, inspected: result.inspected, counts: result.counts, missing: diagnostics.slice(0, 15) }));

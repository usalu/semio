import { readFile } from "node:fs/promises";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { readRustSourceClosureV1, selectRustSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { rustTokenPairs, rustTokens } from "../../../../../../../🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

const [logPath, recordedRoot, observedRoot = process.cwd()] = process.argv.slice(2);
if (!logPath || !recordedRoot) throw Error("Supply the Cargo artifact log and its recorded source root");
type Unit = { package_id: string; manifest_path: string; features: string[]; target: { name: string; src_path: string; kind: string[] } };
const units = new Map<string, Unit>();
for (const line of (await readFile(logPath, "utf8")).split("\n")) {
  if (!line.startsWith('{"reason":"compiler-artifact"')) continue;
  const unit = JSON.parse(line) as Unit;
  if (!unit.package_id.startsWith("path+file:") || !unit.target.kind.includes("lib")) continue;
  const source = relative(recordedRoot, unit.target.src_path), manifest = relative(recordedRoot, unit.manifest_path);
  if (!source || !manifest || [source, manifest].some(p => isAbsolute(p) || p === ".." || p.startsWith(".." + sep))) continue;
  units.set(JSON.stringify([source, manifest, unit.features]), unit);
}
if (!units.size) throw Error("No recorded workspace library units");
const platform = ["unix", 'target_family="unix"', 'target_vendor="apple"', 'target_os="macos"', 'target_arch="aarch64"', 'target_pointer_width="64"', 'target_endian="little"', 'target_env=""', 'panic="unwind"'];
const cache = new Map<string, Promise<Uint8Array | null>>();
function read(path: string) {
  let value = cache.get(path);
  if (!value) { value = readFile(path).catch((error: NodeJS.ErrnoException) => { if (error.code === "ENOENT") return null; throw error; }); cache.set(path, value); }
  return value;
}
const reports: { crate: string; manifest: string; reference: string; file: string; line: number }[] = [];
const skipped: { crate: string; detail: string }[] = [];
for (const [key, unit] of units) {
  const [entry, manifest] = JSON.parse(key) as [string, string];
  const cfg = [...platform, ...unit.features.map(feature => `feature=${JSON.stringify(feature)}`)];
  try {
    const manifestBytes = await read(resolve(observedRoot, manifest));
    if (!manifestBytes) throw Error("manifest missing");
    const doc = runtimeParseTomlV1(new TextDecoder().decode(manifestBytes)) as Record<string, any>;
    const dependencies = new Set<string>([unit.target.name]);
    const add = (value: unknown) => { if (value && typeof value === "object" && !Array.isArray(value)) for (const name of Object.keys(value)) dependencies.add(name.replaceAll("-", "_")); };
    add(doc.dependencies); add(doc["build-dependencies"]);
    for (const target of Object.values(doc.target ?? {}) as any[]) { add(target?.dependencies); add(target?.["build-dependencies"]); }
    const files = await readRustSourceClosureV1([resolve(observedRoot, entry)], observedRoot, cfg, read, { manifestDirectory: dirname(resolve(observedRoot, manifest)), generated: () => {}, compilerGenerated: () => {} }, undefined, false);
    const sources: { path: string; selected: string; tokens: ReturnType<typeof rustTokens> }[] = [];
    const local = new Set<string>();
    for (const file of files) {
      if (file.kind !== "source") continue;
      const bytes = await read(resolve(observedRoot, file.path));
      if (!bytes) throw Error(`source vanished: ${file.path}`);
      const selected = selectRustSourceV1(new TextDecoder().decode(bytes), cfg, file.path), tokens = rustTokens(selected);
      for (let i = 0; i < tokens.length; i++) {
        if (["mod", "as", "crate"].includes(tokens[i]!.text) && tokens[i + 1]?.kind === "identifier") local.add(tokens[i + 1]!.text);
      }
      sources.push({ path: file.path, selected, tokens });
    }
    for (const { path, selected, tokens } of sources) {
      const pairs = rustTokenPairs(tokens), macroBodies: [number, number][] = [];
      for (let i = 0; i < tokens.length - 3; i++) {
        if (tokens[i]?.text !== "macro_rules" || tokens[i + 1]?.text !== "!" || tokens[i + 2]?.kind !== "identifier") continue;
        const open = i + 3, close = pairs.get(open);
        if (close !== undefined) macroBodies.push([open, close]);
      }
      for (let i = 0; i < tokens.length - 1; i++) {
        const token = tokens[i]!;
        if (token.kind !== "identifier" || !token.text.startsWith("semio_") || tokens[i + 1]?.text !== "::" || tokens[i - 1]?.text === "::" || tokens[i - 1]?.text === "." || dependencies.has(token.text) || local.has(token.text) || macroBodies.some(([start, end]) => i > start && i < end)) continue;
        reports.push({ crate: unit.target.name, manifest, reference: token.text, file: path, line: selected.slice(0, token.start).split("\n").length });
      }
    }
  } catch (error) { skipped.push({ crate: unit.target.name, detail: String(error).split("\n", 1)[0]! }); }
}
const unique = [...new Map(reports.map(row => [JSON.stringify(row), row])).values()];
console.log(JSON.stringify({ cases: units.size, skipped, candidates: unique }));

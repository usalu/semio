/** 🔬️ Type-checks exactly the modules the procedural site bundles, seen as the bundler sees them (patches over build input over capture over live): `node host-consistency.ts capture|live <out.json> [capture] [patches] [engines]`; the three optional folders replace the capture,
 * the patch series and the engine products. */
import { existsSync, readFileSync, readdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, extname, join, relative, resolve, sep } from "node:path";
import { overlayPatches } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts";

const live = resolve(import.meta.dirname, "../../../../../../..");
const ts = createRequire(join(live, "package.json"))("typescript");
const capture = process.argv[4] ?? "/Users/ueli/.l/3f08/c/f58975f9e9af";
const input = join(live, ".cache/b/p/m/procedural-site/prototype/input");
const engines = process.argv[6] ?? join(live, ".cache/b/p/m/c/f58975f9e9af270521fb4c2b476c9a78a92d0c0a33faaed14496883c988fb232/browser/prototype");
const [view, out] = [process.argv[2] ?? "capture", process.argv[3]!];
const overlay = `/Users/ueli/.l/3f08/hostcheck/overlay${process.argv[5] ? `-${process.argv[5].split("/").at(-1)}` : ""}`;
if (view === "capture") overlayPatches({ judged: capture, live, patches: process.argv[5] ?? join(import.meta.dirname, "shell-release"), overlay });
const liveSegments = ["node_modules", ".cache", "target", ".git", "🗑️generated", "🤖️generated"];
const is = (path: string, kind: "isFile" | "isDirectory") => { try { return statSync(path)[kind](); } catch { return false; } };

const held = (path: string): string => {
  if (view !== "capture") return path;
  const local = relative(live, path), parts = local.split(sep);
  if (!local || parts[0] === "..") return path;
  if (existsSync(join(overlay, local))) return join(overlay, local);
  if (existsSync(join(input, local)) && !existsSync(join(capture, local))) return join(input, local);
  if (parts.some((part) => liveSegments.includes(part)) || !is(join(capture, parts[0]!), "isDirectory")) return path;
  return join(capture, local);
};
const aliases: Record<string, string> = {
  "@semio-tech/ui-react/test": "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts",
  "@semio-tech/ui-react/runtime": "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts",
  "@semio-tech/ui-react": "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "@semio-tech/assets": "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts",
  "@semio-tech/canvas-react-renderer": "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx",
  "@semio-tech/infinite-world-r3f": "🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx",
  "@semio-tech/framework-renderer-react": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "@semio-tech/framework": "🧰️framework/📦️packages/🟦️typescript/🟦️.ts",
  "@semio-tech/framework-os": "🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts",
};
const paths: Record<string, string[]> = Object.fromEntries(Object.entries(aliases).map(([name, path]) => [name, [join(live, path)]]));
for (const root of [join(engines, "flow"), ...readdirSync(join(engines, "wasm-packages")).map((entry) => join(engines, "wasm-packages", entry))]) {
  const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  const types = manifest.types ?? readdirSync(root).find((name) => name.endsWith(".d.ts") && !name.endsWith(".wasm.d.ts"));
  if (manifest.name && types) paths[manifest.name] = [join(root, types)];
}

const options = { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, lib: ["lib.dom.d.ts", "lib.dom.asynciterable.d.ts", "lib.dom.iterable.d.ts", "lib.esnext.d.ts"], jsx: ts.JsxEmit.ReactJSX, strict: true, esModuleInterop: true, isolatedModules: true, resolveJsonModule: true, allowImportingTsExtensions: true, skipLibCheck: true, noEmit: true, baseUrl: live, paths, types: ["node"], typeRoots: [join(live, "node_modules/@types")] };
const host = ts.createCompilerHost(options, true);
host.getCurrentDirectory = () => live;
host.fileExists = (path: string) => is(held(path), "isFile");
host.readFile = (path: string) => { try { return readFileSync(held(path), "utf8"); } catch { return undefined; } };
host.directoryExists = (path: string) => is(held(path), "isDirectory") || is(path, "isDirectory") && view !== "capture";
host.realpath = (path: string) => { try { return realpathSync(path); } catch { return path; } };
const original = host.getSourceFile.bind(host);
host.getSourceFile = (path: string, language: unknown, ...rest: unknown[]) => { const text = host.readFile(path); return text === undefined ? original(path, language, ...rest) : ts.createSourceFile(path, text, language, true); };

const resolveModule = (specifier: string, from: string): string | undefined => {
  const bare = specifier.split(/[?#]/u)[0]!;
  if ((bare.startsWith(".") || bare.startsWith("/")) && host.fileExists(resolve(dirname(from), bare))) return resolve(dirname(from), bare);
  return ts.resolveModuleName(bare, from, options, host).resolvedModule?.resolvedFileName;
};
const site = join(live, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site");
const queue = [join(site, "🟦️.tsx"), join(live, ".cache/b/p/m/procedural-site/prototype/catalog/🧩️plugins/🟦️.ts")];
const seen = new Set<string>(queue);
const unresolved: string[] = [];
while (queue.length) {
  const from = queue.pop()!;
  const text = host.readFile(from);
  if (text === undefined) { unresolved.push(`missing file ${relative(live, from)}`); continue; }
  const emitted = ts.transpileModule(text, { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, jsx: ts.JsxEmit.ReactJSX, isolatedModules: true }, fileName: from }).outputText;
  const specifiers = ts.preProcessFile(emitted, true, true).importedFiles.map((file: { fileName: string }) => file.fileName);
  for (const match of emitted.matchAll(/new URL\(\s*["'`](\.[^"'`$]+)["'`]\s*,\s*import\.meta\.url/gu)) specifiers.push(match[1]!);
  for (const specifier of specifiers) {
    let target = resolveModule(specifier, from);
    if (target?.endsWith(".d.ts") || !target) {
      if (specifier.startsWith(".")) unresolved.push(`${relative(live, from)} -> ${specifier}`);
      continue;
    }
    if (target.includes(`${sep}node_modules${sep}`) || target.startsWith(engines) || ![".ts", ".tsx", ".js", ".mjs", ".jsx"].includes(extname(target)) || seen.has(target)) continue;
    seen.add(target);
    queue.push(target);
  }
}
const modules = [...seen].filter((path) => /\.tsx?$/u.test(path));
console.log(`${view}: ${seen.size} modules, ${modules.length} TypeScript`);
const program = ts.createProgram({ rootNames: [...modules, join(live, "node_modules/vite/client.d.ts")], options, host });
const found: object[] = [];
for (const path of modules) {
  const source = program.getSourceFile(path);
  if (!source) continue;
  for (const diagnostic of [...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source)]) {
    const { line } = source.getLineAndCharacterOfPosition(diagnostic.start ?? 0);
    found.push({ file: relative(live, path), line: line + 1, code: diagnostic.code, text: source.text.split("\n")[line]?.trim().slice(0, 200), message: ts.flattenDiagnosticMessageText(diagnostic.messageText, " ").slice(0, 600) });
  }
}
writeFileSync(out, JSON.stringify({ modules: [...seen].map((path) => relative(live, path)).sort(), unresolved, found }, null, 1));
console.log(`${found.length} diagnostics, ${unresolved.length} unresolved`);

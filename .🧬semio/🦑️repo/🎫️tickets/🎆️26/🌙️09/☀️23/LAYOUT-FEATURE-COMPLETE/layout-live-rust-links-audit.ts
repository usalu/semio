/** 🔗️ Audits real Rust source mounts and potential crate/dependency drift without invoking Cargo. */
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, selectRustSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const workspace = resolve(process.argv.find(option => option.startsWith("--workspace="))?.slice("--workspace=".length) ?? process.cwd());
const paths = process.argv.includes("--full") ? ["✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any"] : ["✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor", "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card"];
const relevant = await Bun.$`rg --files ${paths} -g Cargo.toml`.cwd(workspace).text();
const analysis = createRustSourceAnalysisV1();
const project = process.argv[2] ?? "wasi";
const target = project === "tests" ? 'cfg(target_os = "macos")' : 'cfg(target_os = "wasi")';
const cfg = project === "tests"
  ? ["test", 'target_arch="aarch64"', 'target_os="macos"', 'target_env=""', 'target_family="unix"', 'target_vendor="apple"', "unix"]
  : ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_vendor="unknown"'];
const readInput = (path: string) => readFile(path).catch(error => {
  if (error.code === "ENOENT") return null;
  throw error;
});

let sourceCount = 0;
const findings = [];
const configured = [];
const count = relevant.trim().split("\n").length;
for (const packageFile of relevant.trim().split("\n")) {
  const full = resolve(workspace, packageFile);
  const crateDir = dirname(full);
  const manifest: any = Bun.TOML.parse(await readFile(full, "utf8"));
  const anchors = [manifest.lib?.path, ...(manifest.bin ?? []).map(row => row.path)].filter(Boolean);
  if (!anchors.length) continue;
  const features = [...(manifest.features?.default ?? [])].filter(feature => !feature.startsWith("dep:") && !feature.includes("/"));
  const active = [...cfg, ...features.map(feature => `feature=${JSON.stringify(feature)}`)];
  const deps = Object.assign({}, manifest.dependencies, ...(project === "tests" ? [manifest["dev-dependencies"]] : []),
    ...Object.entries(manifest.target ?? {}).filter(([key]) => key === target || /not\(target_arch/.test(key) && project === "tests").map(([, row]: [string, any]) => row.dependencies));
  const depsNames = new Set([...Object.keys(deps).map(name => name.replaceAll("-", "_")), manifest.package.name.replaceAll("-", "_")]);
  for (const entry of anchors) {
    const generated = new Set<string>();
    const anchor = resolve(crateDir, entry);
    const id = manifest.package.name;
    let sources;
    try {
      sources = await readRustSourceClosureV1([anchor], workspace, active, readInput, {
        manifestDirectory: crateDir,
        generated: () => undefined,
        compilerGenerated: path => generated.add(path),
      }, analysis);
    } catch (error) {
      findings.push({ id, closure: String(error), details: (error as any).details ?? (error as any).cause });
      continue;
    }
    const root = selectRustSourceV1(await readFile(anchor, "utf8"), active, relative(workspace, anchor));
    const roots = new Set([...root.matchAll(/\bmod\s+([a-z][a-z0-9_]*)\b/gu)].map(match => match[1]));
    for (const [, name] of root.matchAll(/\buse\s+[^;]*?::([a-z][a-z0-9_]*)::\{\s*self\s*[,}]/gu)) roots.add(name);
    for (const prefix of ["use", "extern crate"]) {
      for (const [statement] of root.matchAll(new RegExp("\\b" + prefix + "\\s+[^;]+;", "gu"))) {
        for (const [, name] of statement.matchAll(/(?:\bas\s+|^extern crate\s+|[::{,]\s*)([a-z][a-z0-9_]*)(?=\s*(?:[,};]|$))/gu)) roots.add(name);
      }
    }
    sourceCount += sources.length;
    const cap = manifest.package.metadata?.semio?.["rust-source-boundary"];
    if (project === "wasi" && cap) {
      const files = sources.filter(source => source.kind === "source");
      const stats = { maxSourceFiles: files.length, maxActiveLines: files.reduce((total, file) => total + file.activeLines, 0), maxSourceBytes: files.reduce((total, file) => total + file.bytes, 0) };
      const above = Object.keys(stats).filter(key => typeof cap[key] === "number" && stats[key] > cap[key]);
      if (above.length || process.argv.includes("--bounds")) configured.push({ id, stats, cap, above });
    }
    const suspect = new Map<string, Set<string>>();
    for (const source of sources) {
      if (source.kind === "embedded") continue;
      const text = selectRustSourceV1(await readFile(join(workspace, source.path), "utf8"), active, source.path)
        .replace(/^\s*\/\/[^\n]*$/gmu, "");
      const scope = new Set([...text.matchAll(/\b(?:extern\s+crate\s+[a-z0-9_]+\s+as|use\s+[\w:]+\s+as)\s+([a-z][a-z0-9_]*)/gu)].map(match => match[1]));
      const add = name => {
        if (!suspect.has(name)) suspect.set(name, new Set());
        suspect.get(name)!.add(source.path);
      };
      for (const match of text.matchAll(/(?<![A-Za-z0-9_:])((?:semio_[a-z0-9_]+|serde_json|blake3|sha2|pack|blake3|chrono|wire))::/gu)) {
        const name = match[1];
        if (!depsNames.has(name) && !scope.has(name) && !roots.has(name)) add(name);
      }
      for (const match of text.matchAll(/\bcrate::([a-z][a-z0-9_]*)::/gu)) {
        if (!roots.has(match[1])) add("crate::" + match[1]);
      }
    }
    if (suspect.size) findings.push({ id, suspect: [...suspect].map(([name, paths]) => [name, [...paths].slice(0, 3)]) });
  }
}
console.log(JSON.stringify({ project, count, sourceCount, findings, configured }, null, 2));

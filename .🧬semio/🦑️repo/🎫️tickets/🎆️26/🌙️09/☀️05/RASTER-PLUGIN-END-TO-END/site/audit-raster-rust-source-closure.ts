/** 🕸️ Checks workspace Rust sources named by a prior managed Raster compiler roster. */
import { createReadStream } from "node:fs";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import { createInterface } from "node:readline";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [log, original, workspace, priorSourceRoster] = process.argv.slice(2);
if (!log || !original || !workspace) throw Error("Provide the recorded compiler log and both workspace roots");
const cases = new Map<string, { src: string; manifest: string; name: string; guest: boolean }>();
for await (const line of createInterface({ input: createReadStream(log), crlfDelay: Infinity })) {
  if (!line.startsWith('{"reason":"compiler-artifact"')) continue;
  let row: { target: { src_path: string; name: string }; manifest_path: string; filenames: string[] };
  try { row = JSON.parse(line); } catch { continue; }
  const rel = relative(original, resolve(row.target.src_path));
  const owner = relative(original, row.manifest_path);
  if (rel.startsWith("..") || owner.startsWith("..") || isAbsolute(rel) || isAbsolute(owner)) continue;
  const src = resolve(workspace, rel);
  const manifest = resolve(workspace, owner);
  const guest = row.filenames.some(file => file.includes("/wasm32-wasip2/"));
  cases.set(JSON.stringify([src, guest]), { src, manifest, name: row.target.name, guest });
}
if (priorSourceRoster) {
  const prior: { rows: [string, string | null][] } = await Bun.file(priorSourceRoster).json();
  for (const [path, digest] of prior.rows) {
    if (!digest || !path.endsWith("Cargo.toml")) continue;
    const manifest = resolve(workspace, path);
    if (!await Bun.file(manifest).exists()) continue;
    const cargo = Bun.TOML.parse(await Bun.file(manifest).text()) as { package?: { name: string; autolib?: boolean }; lib?: { path?: string } };
    if (!cargo.package || (!cargo.lib && cargo.package.autolib === false)) continue;
    const src = resolve(dirname(manifest), cargo.lib?.path ?? "src/lib.rs");
    if (!cargo.lib && !await Bun.file(src).exists()) continue;
    cases.set(JSON.stringify([src, true]), { src, manifest, name: cargo.package.name, guest: true });
  }
}
const compilerSources = createRustSourceAnalysisV1();
const supported = { host: ['target_os="macos"', 'target_arch="aarch64"', 'target_family="unix"', "unix"], guest: ['target_os="wasi"', 'target_arch="wasm32"', 'target_family="wasm"', 'target_env="p2"'] };
let checked = 0, missing = 0;
const findings: unknown[] = [];
for (const {src, manifest, name, guest} of cases.values()) {
  if (!await Bun.file(manifest).exists()) {
    missing++;
    continue;
  }
  if (!await Bun.file(src).exists()) {
    findings.push({ name, src: relative(workspace, src), problem: "compile entry absent while its manifest remains", guest });
    continue;
  }
  try {
    const rows = await readRustSourceClosureV1([src], workspace, guest ? supported.guest : supported.host, async path => {
      const file = Bun.file(path);
      return await file.exists() ? new Uint8Array(await file.arrayBuffer()) : null;
    }, { manifestDirectory: dirname(manifest), generated: () => undefined, compilerGenerated: () => {} }, compilerSources, false);
    const counts = rustSourceCountsV1(rows);
    const text = await Bun.file(manifest).text();
    const activeLineLimit = Number(text.match(/^maxActiveLines\s*=\s*(\d+)\s*$/m)?.[1]);
    const fileLimit = Number(text.match(/^maxSourceFiles\s*=\s*(\d+)\s*$/m)?.[1]);
    const bytesLimit = Number(text.match(/^maxSourceBytes\s*=\s*(\d+)\s*$/m)?.[1]);
    if (counts.lines > activeLineLimit || counts.files > fileLimit || counts.bytes > bytesLimit) {
      findings.push({ name, src: relative(workspace, src), counts, activeLineLimit, fileLimit, bytesLimit, guest });
    }
  } catch (error) {
    findings.push({ name, src: relative(workspace, src), problem: String(error), guest });
  }
  if (++checked % 50 === 0) {
    console.log("Checked", checked, "of", cases.size, "observed compiler units");
    await Bun.sleep(0);
  }
}
console.log(JSON.stringify({ checked, retiredManifests: missing, findings }, null, 2));

import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const run = process.argv[2] ?? "wUkPIrh";
const check = Bun.spawn([process.execPath, join(ticket, "check-live-xml-document-metadata.mjs"), run], { stdout: "inherit", stderr: "inherit" });
if (await check.exited) process.exit(1);
const base = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base");
const rootDir = join(base, "🧬️schema/📸️snapshot/📦️packages/🦀️rust");
const textDir = join(base, "🚪️io/📝️text/📸️snapshot");
let text = await readFile(join(textDir, "🦀️.rs"), "utf8");
text = text.replace('#[path = "🧵️document-cursor/🦀️.rs"]', '#[path = ' + JSON.stringify(join(out, "live-xml-cursor.rs")) + ']');
text = text.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, relative) => "#[path = " + JSON.stringify(resolve(textDir, relative)) + "]");
text = text.replace('include_str!("📖️.grammar.semio")', 'include_str!(' + JSON.stringify(join(textDir, "📖️.grammar.semio")) + ')');
const textPath = join(out, "xml-snapshot-live-text.rs");
await writeFile(textPath, text);
let root = await readFile(join(out, "live-xml-snapshot-root.rs"), "utf8");
const anchor = '#[path = "../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]';
if (root.split(anchor).length !== 2) throw Error("changed snapshot text module");
root = root.replace(anchor, '#[path = ' + JSON.stringify(textPath) + ']');
root = root.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, relative) => "#[path = " + JSON.stringify(resolve(rootDir, relative)) + "]");
const rootPath = join(out, "xml-snapshot-live-crate.rs");
await writeFile(rootPath, root);
const graph = await Bun.file(join(".cache/b/r/m/components/runs", run, "l/unit-graph-prototype-00-lean.json")).json();
const unit = graph.units.find(u => u.target.name === "semio_s_artifact_stdio_xml_snapshot" && u.platform === "wasm32-wasip2" && u.mode === "build");
if (!unit) throw Error("missing XML snapshot unit");
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const artifacts = [], directories = new Set([out]);
for (const line of records) {
    let record;
    try { record = JSON.parse(line); } catch { continue; }
    if (record.reason !== "compiler-artifact") continue;
    for (const file of record.filenames ?? []) {
        if (!await Bun.file(file).exists()) continue;
        directories.add(dirname(file));
        artifacts.push({ record, file });
    }
}
const deps = [];
for (const dependency of unit.dependencies) {
    const target = graph.units[dependency.index];
    if (dependency.extern_crate_name === "semio_s_artifact_stdio_xml_snapshot_document") {
        deps.push([dependency.extern_crate_name, join(out, "libsemio_s_artifact_stdio_xml_snapshot_document.rmeta")]);
        continue;
    }
    const match = artifacts.find(({record, file}) => record.package_id === target.pkg_id && record.target.name === target.target.name && (target.target.kind.includes("proc-macro") ? file.endsWith(".dylib") : file.includes("wasm32-wasip2") && file.endsWith(".rmeta")));
    if (!match) throw Error("missing captured dependency " + dependency.extern_crate_name);
    deps.push([dependency.extern_crate_name, match.file]);
}
const rust = join(process.env.HOME, ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const args = ["--edition=2021", "--crate-name", "semio_s_artifact_stdio_xml_snapshot", "--crate-type=lib", "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", rootPath, "-o", join(out, "libsemio_s_artifact_stdio_xml_snapshot.rmeta"),
    ...deps.flatMap(([name, file]) => ["--extern", name + "=" + file]),
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
console.log("Checking actual XML snapshot crate with", deps.length, "captured dependencies");
const child = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit", env: { ...process.env, CARGO_MANIFEST_DIR: rootDir, CARGO_PKG_VERSION: "0.1.0", CARGO_PKG_NAME: "semio-s-artifact-stdio-xml-snapshot" } });
process.exit(await child.exited);

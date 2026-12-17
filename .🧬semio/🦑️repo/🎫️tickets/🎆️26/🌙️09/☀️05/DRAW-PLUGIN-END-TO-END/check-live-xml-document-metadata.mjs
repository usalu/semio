import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const run = process.argv[2] ?? "wUkPIrh";
const stage = Bun.spawn([process.execPath, join(ticket, "stage-svg-bounded-live.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await stage.exited) process.exit(1);
const base = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot");
let source = await readFile(join(out, "live-xml-schema.rs"), "utf8");
source = source.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, relative) => "#[path = " + JSON.stringify(join(base, relative)) + "]");
const schemaPath = join(out, "xml-document-real-schema.rs");
await writeFile(schemaPath, source);
const cratePath = join(out, "xml-document-real-crate.rs");
await writeFile(cratePath, 'extern crate semio_framework_value_derive as value_derive;\n#[path = ' + JSON.stringify(schemaPath) + '] pub mod snapshot;\n');
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const wanted = new Set(["semio_framework_value_equality", "semio_framework_pack_json", "semio_framework_value", "semio_framework_value_persistent", "semio_framework_value_native_owned", "semio_framework_value_derive"]);
const directories = new Set(), found = new Map();
for (const line of records) {
    let record;
    try { record = JSON.parse(line); } catch { continue; }
    if (record.reason !== "compiler-artifact") continue;
    for (const file of record.filenames ?? []) {
        if (!await Bun.file(file).exists()) continue;
        directories.add(dirname(file));
        if (!wanted.has(record.target.name)) continue;
        if (record.target.name === "semio_framework_value_derive" ? file.endsWith(".dylib") : file.includes("wasm32-wasip2") && file.endsWith(".rmeta")) found.set(record.target.name, file);
    }
}
const missing = [...wanted].filter(name => !found.has(name));
if (missing.length) throw Error("missing captured dependencies: " + missing.join(", "));
const rust = join(process.env.HOME, ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const args = ["--edition=2021", "--crate-name", "semio_s_artifact_stdio_xml_snapshot_document", "--crate-type=lib", "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", cratePath, "-o", join(out, "libsemio_s_artifact_stdio_xml_snapshot_document.rmeta"),
    ...[...found].flatMap(([name, file]) => ["--extern", name + "=" + file]),
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
console.log("Checking actual XML document model with", found.size, "captured dependencies");
const child = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
process.exit(await child.exited);

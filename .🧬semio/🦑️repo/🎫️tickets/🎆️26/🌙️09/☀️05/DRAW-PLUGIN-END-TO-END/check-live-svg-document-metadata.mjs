import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const run = process.argv[2] ?? "wUkPIrh";
const check = Bun.spawn([process.execPath, join(ticket, "check-live-xml-document-metadata.mjs"), run], { stdout: "inherit", stderr: "inherit" });
if (await check.exited) process.exit(1);
const cratePath = join(out, "svg-document-real-crate.rs");
const schema = join(out, "live-svg-schema.rs");
const source = 'extern crate semio_framework_value_derive as value_derive;\nextern crate self as semio_s_artifact_stdio_xml;\npub mod schema { pub mod snapshot { pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::*; } }\npub mod component {\n    pub use semio_s_artifact_stdio_svg_snapshot::schema::snapshot::{ViewBox, TransformOp, PathCommand};\n    #[path = ' + JSON.stringify(schema) + '] pub mod document;\n}\n';
await writeFile(cratePath, source);
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const wanted = new Set(["semio_framework_pack_json", "semio_framework_value", "semio_framework_value_native_owned", "semio_framework_value_derive", "semio_s_artifact_stdio_svg_snapshot"]);
const directories = new Set([out]), found = new Map();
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
const args = ["--edition=2021", "--crate-name", "svg_document_real", "--crate-type=lib", "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", cratePath, "-o", join(out, "libsvg_document_real.rmeta"),
    "--extern", "semio_s_artifact_stdio_xml_snapshot_document=" + join(out, "libsemio_s_artifact_stdio_xml_snapshot_document.rmeta"),
    ...[...found].flatMap(([name, file]) => ["--extern", name + "=" + file]),
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
console.log("Checking actual SVG document schema against staged real XML and captured SVG scalar types");
const child = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
process.exit(await child.exited);

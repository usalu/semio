import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const run = process.argv[2] ?? "wUkPIrh";
const check = Bun.spawn([process.execPath, join(ticket, "check-live-xml-document-metadata.mjs"), run], { stdout: "inherit", stderr: "inherit" });
if (await check.exited) process.exit(1);
const base = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base");
const text = await readFile(join(base, "🚪️io/📝️text/📸️snapshot/🦀️.rs"), "utf8");
const functions = ["parse_xml_declaration_prolog", "parse_misc", "parse_attrs"].map(name => {
    const start = text.indexOf("pub(crate) fn " + name + "(");
    if (start < 0 || text.indexOf("pub(crate) fn " + name + "(", start + 1) >= 0) throw Error("changed XML parser " + name);
    const end = text.indexOf("\n}\n", start);
    if (end < 0) throw Error("missing XML parser end " + name);
    return text.slice(start, end + 2);
}).join("\n");
const cursor = join(out, "live-xml-cursor.rs");
const crate = `pub mod schema { pub mod snapshot { pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::*; } }
pub mod standards { pub mod v1_0 { pub mod subsets { pub mod base { pub mod schema { pub mod snapshot { pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::*; } } } } } }
pub mod codec {
    use crate::schema::snapshot::*;
    use crate::schema::snapshot::lexemes::{parse_attr_value, parse_attr_value_quoted, parse_doctype, parse_name, skip_ws, xml_unescape_text};
` + functions + '\n#[path = ' + JSON.stringify(cursor) + '] pub mod document_cursor;\n}\n';
const cratePath = join(out, "xml-cursor-real-crate.rs");
await writeFile(cratePath, crate);
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const directories = new Set([out]);
let value;
for (const line of records) {
    let record;
    try { record = JSON.parse(line); } catch { continue; }
    if (record.reason !== "compiler-artifact") continue;
    for (const file of record.filenames ?? []) {
        if (!await Bun.file(file).exists()) continue;
        directories.add(dirname(file));
        if (record.target.name === "semio_framework_value" && file.includes("wasm32-wasip2") && file.endsWith(".rmeta")) value = file;
    }
}
if (!value) throw Error("missing wasm framework value metadata");
const rust = join(process.env.HOME, ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const args = ["--edition=2021", "--crate-name", "xml_cursor_real", "--crate-type=lib", "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", cratePath, "-o", join(out, "libxml_cursor_real.rmeta"),
    "--extern", "semio_framework_value=" + value,
    "--extern", "semio_s_artifact_stdio_xml_snapshot_document=" + join(out, "libsemio_s_artifact_stdio_xml_snapshot_document.rmeta"),
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
console.log("Checking actual XML cursor and parser helpers against the staged real XML model");
const child = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
process.exit(await child.exited);

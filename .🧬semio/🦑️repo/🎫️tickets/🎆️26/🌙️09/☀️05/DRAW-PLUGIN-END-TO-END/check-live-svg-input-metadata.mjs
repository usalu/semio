import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const run = process.argv[2] ?? "wUkPIrh";
for (const name of ["check-live-xml-cursor-metadata.mjs", "check-live-svg-document-metadata.mjs"]) {
    const check = Bun.spawn([process.execPath, join(ticket, name), run], { stdout: "inherit", stderr: "inherit" });
    if (await check.exited) process.exit(1);
}
const base = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base");
const fullAttributes = await readFile(join(out, "live-svg-attributes.rs"), "utf8");
const numberStart = fullAttributes.indexOf("struct NumCursor");
const numberEnd = fullAttributes.indexOf("/// 🧩 Real", numberStart);
if (numberStart < 0 || numberEnd < 0) throw Error("changed SVG number and path helpers");
const extract = name => {
    const start = fullAttributes.indexOf("pub fn " + name + "(");
    const end = fullAttributes.indexOf("\n}\n", start);
    if (start < 0 || end < 0 || fullAttributes.indexOf("pub fn " + name + "(", start + 1) >= 0) throw Error("changed SVG helper " + name);
    return fullAttributes.slice(start, end + 2);
};
const attributes = "use crate::schema::snapshot::*;\nuse semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument,XmlNode,XmlAttr};\n" + fullAttributes.slice(numberStart, numberEnd) + "\n" + ["bind_svg_attribute", "bind_svg_node", "bind_svg_document"].map(extract).join("\n");
const attributesPath = join(out, "svg-attributes-real.rs");
await writeFile(attributesPath, attributes);
let input = await readFile(join(out, "live-svg-input.rs"), "utf8");
input = input.replace('#[path = "🌳️binding.rs"]', '#[path = ' + JSON.stringify(join(out, "live-svg-binding.rs")) + ']');
const inputPath = join(out, "svg-input-real.rs");
await writeFile(inputPath, input);
const svgText = await readFile(join(base, "🚪️io/📝️text/📸️snapshot/🦀️.rs"), "utf8");
const start = svgText.indexOf("pub fn bind_svg_xml_document(");
const end = svgText.indexOf("\n}\n", start);
if (start < 0 || end < 0) throw Error("changed SVG document binding entrypoint");
const bind = svgText.slice(start, end + 2);
const crate = `extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
    pub use semio_s_artifact_stdio_svg_snapshot::schema::snapshot::*;
    pub use svg_document_real::component::document::{SvgAttributeValue, SvgLength, SvgPoint, SvgAttr, SvgNode, SvgDocument, SvgReadyElement, SvgRetireVec, SvgRetireDeque, retire_svg_document};
    pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::{XmlDocument, XmlNode, XmlAttr, XmlDeclaration, XmlDoctype, XmlExternalId, XmlDtdDeclaration};
    pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::ownership;
} }
pub mod standards {
    pub mod v1_0 { pub mod subsets { pub mod base { pub mod io { pub mod text { pub mod snapshot {
        pub use xml_cursor_real::codec::document_cursor::{XmlCursorStep, XmlDocumentCursor};
        pub mod document_cursor { pub use xml_cursor_real::codec::document_cursor::*; }
    } } } } } }
    pub mod v1_1 { pub mod subsets { pub mod base { pub mod io { pub mod text { pub mod snapshot { pub use crate::component::attributes; } } } } } }
}
pub mod component {
    use crate::schema::snapshot::{SvgDocument, SvgNode};
    #[path = ` + JSON.stringify(attributesPath) + `] pub mod attributes;
    #[path = ` + JSON.stringify(inputPath) + `] pub mod xml_input;
` + bind + '\n}\n';
const cratePath = join(out, "svg-input-real-crate.rs");
await writeFile(cratePath, crate + "\n" + await readFile(join(ticket, "svg-input-existing-api-check.rs"), "utf8"));
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const wanted = new Set(["semio_framework_value", "semio_framework_value_derive", "semio_framework_value_native_owned", "semio_framework_dsl_record", "semio_s_artifact_stdio_svg_snapshot"]);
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
const args = ["--edition=2021", "--crate-name", "svg_input_real", "--crate-type=lib", "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", cratePath, "-o", join(out, "libsvg_input_real.rmeta"),
    "--extern", "semio_s_artifact_stdio_xml_snapshot_document=" + join(out, "libsemio_s_artifact_stdio_xml_snapshot_document.rmeta"),
    "--extern", "xml_cursor_real=" + join(out, "libxml_cursor_real.rmeta"),
    "--extern", "svg_document_real=" + join(out, "libsvg_document_real.rmeta"),
    ...[...found].flatMap(([name, file]) => ["--extern", name + "=" + file]),
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
console.log("Checking actual SVG input, binder and selected attribute helpers against staged XML/SVG models");
const child = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
process.exit(await child.exited);

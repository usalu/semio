import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const prepare = Bun.spawn([process.execPath, join(ticket, "prepare-svg-input-tag-full-retirement.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await prepare.exited) process.exit(1);
let source = await readFile(join(generated, "svg-input-tag-full-retirement.rs"), "utf8");
const once = (before, after) => {
    if (source.split(before).length !== 2) throw Error("changed bounded XML anchor: " + before);
    source = source.replace(before, after);
};
once("#[derive(Default,semio_framework_value::RetireOwned)] pub struct XmlDocument", "#[derive(Default)] pub struct XmlDocument");
once("#[derive(semio_framework_value::RetireOwned)] pub struct XmlDoctype { pub prolog_position:u64 }", "pub struct XmlDoctype { pub prolog_position:u64, pub name:String, pub external_id:Option<XmlExternalId>, pub declarations:Vec<XmlDtdDeclaration> }\n    #[derive(semio_framework_value::RetireOwned)] pub enum XmlExternalId { System { system_id:String }, Public { public_id:String, system_id:String } }\n    #[derive(semio_framework_value::RetireOwned)] pub enum XmlDtdDeclaration { Entity { parameter:bool, name:String, value:String } }");
once("#[derive(semio_framework_value::RetireOwned)] #[retire_owned(recursive)] pub enum XmlNode", "pub enum XmlNode");
once("    pub fn validate_xml_document_boundaries", await readFile(join(ticket, "xml-schema-bounded-retirement.rs"), "utf8") + "\n" + await readFile(join(ticket, "xml-wide-node-test-helpers.rs"), "utf8") + "\n    pub fn validate_xml_document_boundaries");
once("#[derive(semio_framework_value::RetireOwned)]\nstruct OpenElement {", "struct OpenElement {");
once("#[derive(semio_framework_value::RetireOwned)]\npub struct XmlDocumentCursor {", "pub struct XmlDocumentCursor {");
const anchor = "/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n";
once(anchor, await readFile(join(ticket, "xml-cursor-bounded-retirement.rs"), "utf8") + "\n" + anchor);
const fixtures = JSON.parse(await readFile(join(ticket, "xml-open-stack-funded.json"), "utf8"));
const wideTest = (await readFile(join(ticket, "svg-input-wide-xml-readiness-test.rs"), "utf8")).replace("__COUNT__", String(fixtures.largeXmlChildCount));
const deepTest = (await readFile(join(ticket, "svg-input-deep-xml-retirement-test.rs"), "utf8")).replace("__DEPTH__", String(fixtures.deepXmlDepth));
const last = source.lastIndexOf("\n}\n\n}\n");
if (last < 0) throw Error("changed test module tail");
source = source.slice(0, last) + "\n" + wideTest + "\n" + deepTest + source.slice(last);
await writeFile(join(generated, "svg-input-bounded-xml.rs"), source);

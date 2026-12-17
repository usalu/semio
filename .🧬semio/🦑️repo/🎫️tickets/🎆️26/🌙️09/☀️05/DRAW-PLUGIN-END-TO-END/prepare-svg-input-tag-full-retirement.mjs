import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const prepare = Bun.spawn([process.execPath, join(ticket, "prepare-xml-funded-stack-harness.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await prepare.exited) process.exit(1);
let source = await readFile(join(generated, "xml-funded-stack-harness.rs"), "utf8");
const first = source.indexOf("mod schema");
const last = source.indexOf("use codec::cursor::{XmlDocumentCursor,XmlStackAdvance,XmlCursorStep};");
if (first < 0 || last < first) throw Error("changed cursor harness");
source = source.slice(first, last);
const replaceOnce = (before, after) => {
    if (source.split(before).length !== 2) throw Error("changed anchor: " + before);
    source = source.replace(before, after);
};
replaceOnce("#[derive(Default)] pub struct XmlDocument", "#[derive(Default,semio_framework_value::RetireOwned)] pub struct XmlDocument");
replaceOnce("    pub struct XmlDeclaration;", "    #[derive(semio_framework_value::RetireOwned)] pub struct XmlDeclaration;");
replaceOnce("    pub struct XmlDoctype", "    #[derive(semio_framework_value::RetireOwned)] pub struct XmlDoctype");
replaceOnce("    pub struct XmlAttr { pub name:String, pub value:String }", await readFile(join(ticket, "xml-attribute-readiness-probe.rs"), "utf8"));
replaceOnce("    pub enum XmlNode", "    #[derive(semio_framework_value::RetireOwned)] #[retire_owned(recursive)] pub enum XmlNode");
replaceOnce("enum Phase {", "#[derive(semio_framework_value::RetireOwned)]\nenum Phase {");
for (const name of ["BoundaryComment", "ContentText", "OpenElement"]) replaceOnce("struct " + name + " {", "#[derive(semio_framework_value::RetireOwned)]\nstruct " + name + " {");
for (const name of ["XmlDocumentCursor", "XmlTagCapture"]) replaceOnce("pub struct " + name + " {", "#[derive(semio_framework_value::RetireOwned)]\npub struct " + name + " {");
for (const name of ["TagPhase", "XmlTagItem"]) replaceOnce((name === "TagPhase" ? "enum " : "pub enum ") + name + " {", "#[derive(semio_framework_value::RetireOwned)]\n" + (name === "TagPhase" ? "enum " : "pub enum ") + name + " {");
replaceOnce("    pub fn validate_xml_document_boundaries", "    #[derive(Default,semio_framework_value::RetireOwned)] pub struct SvgDocument { pub root: Option<String> }\n    pub fn validate_xml_document_boundaries");
const bounded = await readFile(join(ticket, "xml-tag-bounded-retirement.rs"), "utf8") + "\n" + await readFile(join(ticket, "xml-tag-large-test-helpers.rs"), "utf8");
replaceOnce("/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n", bounded + "\n/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n");
const svgPath = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🦀️.rs");
let svg = await readFile(svgPath, "utf8");
const svgOnce = (before, after) => {
    if (svg.split(before).length !== 2) throw Error("changed SVG anchor: " + before);
    svg = svg.replace(before, after);
};
svgOnce("//! 🧵️", "// 🧵️");
svgOnce("use semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument;", "use crate::schema::snapshot::XmlDocument;");
svgOnce("use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{XmlCursorStep, XmlDocumentCursor};", "use crate::codec::cursor::{XmlDocumentCursor, XmlTagCapture, XmlTagAccumulator};\npub use crate::codec::cursor::{XmlCursorStep, XmlTagCaptureTurn, XmlTagCaptureError, XmlTagBuildTurn, XmlTagBuffer, XmlTagCommitTurn, XmlStackAdvance};");
const binding = `#[derive(semio_framework_value::RetireOwned)]
pub struct SvgBindingRetirement { native: XmlDocument, output: SvgDocument }
pub struct SvgTreeBinding { native: XmlDocument, output: SvgDocument, done: bool }
impl SvgTreeBinding {
    fn new(native: XmlDocument) -> Self { Self { native, output: SvgDocument::default(), done: false } }
    fn advance(&mut self, _: usize) -> Result<bool, String> { Ok(self.done) }
    fn take(&mut self) -> Result<SvgDocument, String> { Ok(std::mem::take(&mut self.output)) }
    fn output_taken(&self) -> bool { self.done }
    fn into_retirement(self) -> SvgBindingRetirement { SvgBindingRetirement { native: self.native, output: self.output } }
}
`;
svgOnce('#[path = "🌳️binding.rs"]\nmod binding;\npub use binding::SvgTreeBinding;\n#[cfg(test)]\n#[path = "🧪️binding.rs"]\nmod binding_tests;', binding);
svgOnce("pub struct SvgXmlInput { cursor: XmlDocumentCursor,", "pub struct SvgXmlInput { cursor: XmlDocumentCursor, tag_capture: Option<XmlTagCapture>, tag_accumulator: Option<XmlTagAccumulator>,");
svgOnce("Self { cursor: XmlDocumentCursor::new(text), pending:", "Self { cursor: XmlDocumentCursor::new(text), tag_capture: None, tag_accumulator: None, pending:");
svgOnce('        if budget == 0 { return Err("SVG XML input requires a positive work budget".into()); }', '        if self.tag_accumulator.is_some() { return Err("SVG funded tag owner is active".into()); }\n        if budget == 0 { return Err("SVG XML input requires a positive work budget".into()); }');
svgOnce('        if !self.cancelled { return Err("SVG XML input is not cancelled".into()); }', '        if !self.cancelled { return Err("SVG XML input is not cancelled".into()); }\n        if self.tag_capture.is_some() || self.tag_accumulator.is_some() { return Err("SVG funded tag owner retains the source".into()); }');

svgOnce("/// 📥️ Owns the source", await readFile(join(ticket, "svg-input-funded-completion.rs"), "utf8") + "\n" + await readFile(join(ticket, "svg-input-tag-retirement-carrier.rs"), "utf8") + "\n/// 📥️ Owns the source");
svgOnce("    /// 🎨️ Binds the completed XML tree", await readFile(join(ticket, "svg-input-tag-owner-method.rs"), "utf8") + "\n" + await readFile(join(ticket, "svg-input-tag-retirement-method.rs"), "utf8") + "\n    /// 🎨️ Binds the completed XML tree");
const fixtures = JSON.parse(await readFile(join(ticket, "xml-open-stack-funded.json"), "utf8"));
const fixture = fixtures.tagCapture.source;
const nested = JSON.parse(await readFile(join(ticket, "svg-input-retirement.json"), "utf8")).cases.find(row => row.mode === "pending").source;
let test = (await readFile(join(ticket, "svg-input-tag-full-retirement-test.rs"), "utf8")).replace("__FIXTURE__", JSON.stringify(fixture)).replace("__NESTED_FIXTURE__", JSON.stringify(nested));
if (!test.endsWith("}\n")) throw Error("changed test module");
test = test.slice(0, -2) + (await readFile(join(ticket, "svg-input-large-tag-readiness-test.rs"), "utf8")).replace("__COUNT__", String(fixtures.largeTagAttributeCount)) + "\n}\n";
source += "\nfn bind_svg_xml_document(_: schema::snapshot::XmlDocument) -> Result<schema::snapshot::SvgDocument, String> { Ok(Default::default()) }\nmod svg {\n" + svg + "\n" + test + "\n}\n";
await writeFile(join(generated, "svg-input-tag-full-retirement.rs"), source);

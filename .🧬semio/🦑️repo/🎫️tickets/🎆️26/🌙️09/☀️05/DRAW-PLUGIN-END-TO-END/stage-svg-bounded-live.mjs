import { readFile, writeFile, mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
await mkdir(out, { recursive: true });
const xmlBase = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base";
const svgBase = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base";
const load = path => readFile(resolve(path), "utf8");
const fragment = name => readFile(join(ticket, name), "utf8");
const replace = (text, before, after, label) => {
    if (text.split(before).length !== 2) throw Error("changed " + label);
    return text.replace(before, after);
};
const withoutRetireDerive = (text, declaration, recursive = false) => {
    const at = text.indexOf(declaration);
    if (at < 0 || text.indexOf(declaration, at + 1) >= 0) throw Error("changed " + declaration);
    const start = text.lastIndexOf("#[derive(", at);
    if (start < 0) throw Error("missing derive for " + declaration);
    const end = text.indexOf("\n", start);
    const derive = text.slice(start, end);
    if (!derive.includes("semio_framework_value::RetireOwned, ")) throw Error("missing retirement derive for " + declaration);
    text = text.slice(0, start) + derive.replace("semio_framework_value::RetireOwned, ", "") + text.slice(end);
    if (recursive) {
        const updated = text.indexOf(declaration);
        const line = "#[retire_owned(recursive)]\n";
        const annotation = text.lastIndexOf(line, updated);
        if (annotation < start || annotation > updated) throw Error("missing recursive annotation for " + declaration);
        text = text.slice(0, annotation) + text.slice(annotation + line.length);
    }
    return text;
};

let xmlSchema = await load(xmlBase + "/🧬️schema/📸️snapshot/🦀️.rs");
for (const [declaration, recursive] of [["pub enum XmlNode {", true], ["pub struct XmlDocument {", false], ["pub struct XmlDoctype {", false]]) xmlSchema = withoutRetireDerive(xmlSchema, declaration, recursive);
xmlSchema += "\n" + await fragment("xml-schema-bounded-retirement.rs");

let xmlSnapshotRoot = await load(xmlBase + "/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs");
xmlSnapshotRoot = replace(xmlSnapshotRoot, "XmlDoctype, XmlDocument, XmlDtdDeclaration, XmlExternalId, XmlNode, XmlQuote,", "XmlDoctype, XmlDocument, XmlDtdDeclaration, XmlExternalId, XmlNode, XmlQuote, XmlRetireVec,", "XML snapshot vector re-export");

let cursor = await load(xmlBase + "/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs");
cursor = replace(cursor, "#[derive(Clone, Copy, PartialEq, Eq)]\nenum Phase {", "#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]\nenum Phase {", "XML phase");
for (const type of ["BoundaryComment", "ContentText"]) cursor = replace(cursor, "struct " + type + " {", "#[derive(semio_framework_value::RetireOwned)]\nstruct " + type + " {", "XML " + type);
let tag = await fragment("xml-tag-capture-candidate.rs");
for (const [declaration, prefix] of [["enum TagPhase {", ""], ["pub enum XmlTagItem {", ""], ["pub struct XmlTagCapture {", ""]]) tag = replace(tag, declaration, "#[derive(semio_framework_value::RetireOwned)]\n" + declaration, "tag " + declaration);
const stackAdvance = "/// 🚧️ Outcome of an XML turn guarded against unfunded collection and text growth.\npub enum XmlStackAdvance { NoWork, NeedsOpenSlot, NeedsTextBuffer, NeedsTextCapacity, NeedsChildSlot, Advanced(XmlCursorStep) }\n";
const stepAnchor = "/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n";
cursor = replace(cursor, stepAnchor, tag + "\n" + await fragment("xml-tag-accumulator-candidate.rs") + "\n" + await fragment("xml-tag-bounded-retirement.rs") + "\n" + await fragment("xml-cursor-bounded-retirement.rs") + "\n" + stackAdvance + "\n" + stepAnchor, "XML cursor type insertion");
const methodAnchor = "    /// 📏️ Source bytes scanned or consumed so far.\n";
cursor = replace(cursor, methodAnchor, await fragment("xml-open-stack-funded-method.rs") + "\n" + methodAnchor, "XML cursor method insertion");

let svgSchema = await load(svgBase + "/🧬️schema/📸️snapshot/🧩️document/🦀️.rs");
for (const declaration of ["pub enum SvgAttributeValue {", "pub struct SvgAttr {", "pub enum SvgNode {", "pub struct SvgDocument {"]) svgSchema = withoutRetireDerive(svgSchema, declaration);
svgSchema += "\n" + await fragment("svg-schema-bounded-retirement.rs");

let binder = await load(svgBase + "/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🌳️binding.rs");
const binderAnchor = "/// 🌳️ Owns both sides of a resumable SVG tree transfer.";
const binderOwner = "/// 🧺️ Owns all binder allocations until their funded retirement completes.\npub struct SvgBindingRetirement { native: XmlDocument, output: SvgDocument, stack: Vec<Element>, current: Option<XmlNode>, path: Option<PendingPath> }\n";
binder = replace(binder, binderAnchor, binderOwner + "\n" + await fragment("svg-binder-bounded-retirement.rs") + "\n" + binderAnchor, "SVG binder carrier");
binder = replace(binder, "impl SvgTreeBinding {", `impl SvgTreeBinding {
    pub(crate) fn into_retirement(mut self) -> SvgBindingRetirement {
        SvgBindingRetirement { native: std::mem::take(&mut self.native), output: std::mem::take(&mut self.output), stack: std::mem::take(&mut self.stack), current: self.current.take(), path: self.path.take() }
    }
    pub(crate) fn output_taken(&self) -> bool { self.lane == 6 }
`, "SVG binder handoff");
binder = replace(binder, "if let Some(attr) = frame.attrs.pop_front() {\n                if attr.name == \"d\" {", "if let Some(attr) = frame.attrs.front() {\n                if attr.name == \"d\" {\n                    let attr = frame.attrs.pop_front().expect(\"checked attribute\");", "SVG attribute frontier");
binder = replace(binder, "let value = super::super::attributes::bind_svg_attribute(&attr.name, &attr.value)?;\n                    frame.bound_attrs.push", "let value = super::super::attributes::bind_svg_attribute(&attr.name, &attr.value)?;\n                    let attr = frame.attrs.pop_front().expect(\"checked attribute\");\n                    frame.bound_attrs.push", "SVG attribute retained on error");

let attributes = await load(svgBase + "/🚪️io/📝️text/📸️snapshot/🧮️attributes/🦀️.rs");
attributes = replace(attributes, "#[derive(Default)]\npub(crate) struct PathDataCursor", "#[derive(Default,semio_framework_value::RetireOwned)]\npub(crate) struct PathDataCursor", "SVG path cursor");

let svgInput = await load(svgBase + "/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🦀️.rs");
svgInput = replace(svgInput, "pub use binding::SvgTreeBinding;", "pub use binding::{SvgTreeBinding, SvgBindingRetirement};\nuse semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::document_cursor::{XmlTagCapture, XmlTagAccumulator};\npub use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::document_cursor::{XmlTagCaptureTurn, XmlTagCaptureError, XmlTagBuildTurn, XmlTagBuffer, XmlTagCommitTurn, XmlStackAdvance};", "SVG input imports");
svgInput = replace(svgInput, "use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{XmlCursorStep, XmlDocumentCursor};", "pub use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::XmlCursorStep;\nuse semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::XmlDocumentCursor;", "SVG cursor step re-export");
svgInput = replace(svgInput, "pub struct SvgXmlInput { cursor: XmlDocumentCursor,", "pub struct SvgXmlInput { cursor: XmlDocumentCursor, tag_capture: Option<XmlTagCapture>, tag_accumulator: Option<XmlTagAccumulator>,", "SVG input fields");
svgInput = replace(svgInput, "Self { cursor: XmlDocumentCursor::new(text), pending:", "Self { cursor: XmlDocumentCursor::new(text), tag_capture: None, tag_accumulator: None, pending:", "SVG input initial fields");
svgInput = replace(svgInput, "        if budget == 0 { return Err(\"SVG XML input requires a positive work budget\".into()); }", "        if self.tag_accumulator.is_some() { return Err(\"SVG funded tag owner is active\".into()); }\n        if budget == 0 { return Err(\"SVG XML input requires a positive work budget\".into()); }", "SVG old parser guard");
svgInput = replace(svgInput, "        if !self.cancelled { return Err(\"SVG XML input is not cancelled\".into()); }", "        if !self.cancelled { return Err(\"SVG XML input is not cancelled\".into()); }\n        if self.tag_capture.is_some() || self.tag_accumulator.is_some() { return Err(\"SVG funded tag owner retains the source\".into()); }", "SVG source guard");
svgInput = replace(svgInput, "        self.binding = None;\n        Ok(document)", "        Ok(document)", "SVG binder shell retention");
svgInput = replace(svgInput, "/// 📥️ Owns the source", await fragment("svg-input-funded-completion.rs") + "\n" + await fragment("svg-input-tag-retirement-carrier.rs") + "\n/// 📥️ Owns the source", "SVG input carrier");
svgInput = replace(svgInput, "    /// 🎨️ Binds the completed XML tree", await fragment("svg-input-tag-owner-method.rs") + "\n" + await fragment("svg-input-tag-retirement-method.rs") + "\n    /// 🎨️ Binds the completed XML tree", "SVG input methods");

let svgText = await load(svgBase + "/🚪️io/📝️text/📸️snapshot/🦀️.rs");
svgText = replace(svgText, "pub use xml_input::{SvgXmlInput, SvgXmlInputProgress};", "pub use xml_input::{SvgXmlInput, SvgXmlInputProgress, SvgFundedInputTurn, XmlCursorStep, XmlStackAdvance, XmlTagCaptureTurn, XmlTagCaptureError, XmlTagBuildTurn, XmlTagBuffer, XmlTagCommitTurn};", "SVG input public re-exports");

const outputs = [["xml-schema.rs", xmlSchema], ["xml-cursor.rs", cursor], ["xml-snapshot-root.rs", xmlSnapshotRoot], ["svg-schema.rs", svgSchema], ["svg-binding.rs", binder], ["svg-attributes.rs", attributes], ["svg-input.rs", svgInput], ["svg-text-snapshot.rs", svgText]];
for (const [name, content] of outputs) await writeFile(join(out, "live-" + name), content);
console.log("Prepared guarded overlays for", outputs.length, "live files; originals unchanged.");

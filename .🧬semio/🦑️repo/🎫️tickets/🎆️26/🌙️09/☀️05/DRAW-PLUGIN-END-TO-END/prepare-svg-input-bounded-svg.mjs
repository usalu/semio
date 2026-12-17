import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const prep = Bun.spawn([process.execPath, join(ticket, "prepare-svg-input-bounded-xml.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await prep.exited) process.exit(1);
let source = await readFile(join(generated, "svg-input-bounded-xml.rs"), "utf8");
const once = (before, after) => {
    if (source.split(before).length !== 2) throw Error("changed bounded SVG anchor: " + before);
    source = source.replace(before, after);
};
source = "extern crate self as semio_s_artifact_stdio_xml;\n" + source;
let model = `
#[derive(Default,semio_framework_value::RetireOwned)] pub struct SvgLength { pub magnitude:f64, pub unit:String }
#[derive(Default,semio_framework_value::RetireOwned)] pub struct ViewBox { pub min_x:f64, pub min_y:f64, pub width:f64, pub height:f64 }
#[derive(semio_framework_value::RetireOwned)] pub enum TransformOp { Translate(f64) }
#[derive(semio_framework_value::RetireOwned)] pub enum PathCommand { MoveTo { x:f64, y:f64 } }
#[derive(semio_framework_value::RetireOwned)] pub struct SvgPoint { pub x:f64, pub y:f64 }
pub enum SvgAttributeValue { Text(String), LocalReference(String), Number(f64), Length(SvgLength), ViewBox(ViewBox), Transform(Vec<TransformOp>), Points(Vec<SvgPoint>), PathData(Vec<PathCommand>) }
pub struct SvgAttr { pub name:String, pub value:SvgAttributeValue }
pub enum SvgNode { Element { name:String, attrs:Vec<SvgAttr>, children:Vec<SvgNode> }, Text { text:String }, CData { text:String }, Comment { text:String }, ProcessingInstruction { target:String, data:String } }
#[derive(Default)] pub struct SvgDocument { pub declaration:Option<XmlDeclaration>, pub doctype:Option<XmlDoctype>, pub prolog:Vec<SvgNode>, pub root:Option<SvgNode>, pub epilog:Vec<SvgNode> }
pub fn retire_svg_document(_: SvgDocument) {}
pub mod ownership { pub fn retire_xml_document(_: super::XmlDocument) {} }
`;
model = model.replace("#[derive(semio_framework_value::RetireOwned)] pub enum PathCommand { MoveTo { x:f64, y:f64 } }", await readFile(join(ticket, "svg-path-readiness-probe.rs"), "utf8"));
once("#[derive(Default,semio_framework_value::RetireOwned)] pub struct SvgDocument { pub root: Option<String> }", model + "\n" + await readFile(join(ticket, "svg-schema-bounded-retirement.rs"), "utf8") + "\n" + await readFile(join(ticket, "svg-wide-node-test-helpers.rs"), "utf8") + "\n" + await readFile(join(ticket, "svg-path-test-helpers.rs"), "utf8"));
const attributes = `
mod attributes {
    use crate::schema::snapshot::{PathCommand, SvgAttributeValue};
    #[derive(Default,semio_framework_value::RetireOwned)] pub struct PathDataCursor { pos:usize }
    impl PathDataCursor { pub fn next(&mut self, _: &str) -> Result<Option<PathCommand>,String> { Ok(None) } }
    pub fn bind_svg_attribute(_: &str, value: &str) -> Result<SvgAttributeValue,String> { Ok(SvgAttributeValue::Text(value.into())) }
}
`;
once("mod svg {\n", attributes + "\nmod svg {\n");
const oldBinding = `#[derive(semio_framework_value::RetireOwned)]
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
const binderPath = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🌳️binding.rs");
let binder = await readFile(binderPath, "utf8");
const b = (before, after) => {
    if (binder.split(before).length !== 2) throw Error("changed binder anchor: " + before);
    binder = binder.replace(before, after);
};
b("//! 🌳️", "// 🌳️");
b("/// 🌳️ Owns both sides of a resumable SVG tree transfer.", `/// 🧺️ Owns all binder allocations until their funded retirement completes.
pub struct SvgBindingRetirement { native: XmlDocument, output: SvgDocument, stack: Vec<Element>, current: Option<XmlNode>, path: Option<PendingPath> }

` + (await readFile(join(ticket, "svg-binder-bounded-retirement.rs"), "utf8")).replace("crate::schema::snapshot::document::svg_retirement_sealed", "crate::schema::snapshot::svg_retirement_sealed") + "\n/// 🌳️ Owns both sides of a resumable SVG tree transfer.");
b("impl SvgTreeBinding {", `impl SvgTreeBinding {
    pub(crate) fn into_retirement(mut self) -> SvgBindingRetirement {
        SvgBindingRetirement { native: std::mem::take(&mut self.native), output: std::mem::take(&mut self.output), stack: std::mem::take(&mut self.stack), current: self.current.take(), path: self.path.take() }
    }
    pub(crate) fn output_taken(&self) -> bool { self.lane == 6 }
`);
b("if let Some(attr) = frame.attrs.pop_front() {\n                if attr.name == \"d\" {", "if let Some(attr) = frame.attrs.front() {\n                if attr.name == \"d\" {\n                    let attr = frame.attrs.pop_front().expect(\"checked attribute\");");
b("let value = super::super::attributes::bind_svg_attribute(&attr.name, &attr.value)?;\n                    frame.bound_attrs.push", "let value = super::super::attributes::bind_svg_attribute(&attr.name, &attr.value)?;\n                    let attr = frame.attrs.pop_front().expect(\"checked attribute\");\n                    frame.bound_attrs.push");
once(oldBinding, "mod binding {\n" + binder + "\n" + await readFile(join(ticket, "svg-binder-large-test-helpers.rs"), "utf8") + "\n}\npub use binding::{SvgTreeBinding, SvgBindingRetirement};\n");
const fixtures = JSON.parse(await readFile(join(ticket, "xml-open-stack-funded.json"), "utf8"));
const binderTest = (await readFile(join(ticket, "svg-input-binder-readiness-test.rs"), "utf8")).replace("__COUNT__", String(fixtures.largeTagAttributeCount));
const outputTest = (await readFile(join(ticket, "svg-input-output-readiness-test.rs"), "utf8")).replace("__COUNT__", String(fixtures.largeXmlChildCount));
const pathTest = (await readFile(join(ticket, "svg-input-path-readiness-test.rs"), "utf8")).replace("__COUNT__", String(fixtures.largeTagAttributeCount));
const stackTest = await readFile(join(ticket, "svg-input-stack-forwarding-test.rs"), "utf8");
const completionTest = (await readFile(join(ticket, "svg-input-funded-completion-test.rs"), "utf8")).replace("__COMPLETION_FIXTURE__", JSON.stringify(fixtures.completionSource));
const last = source.lastIndexOf("\n}\n\n}\n");
if (last < 0) throw Error("changed binder test tail");
source = source.slice(0, last) + "\n" + binderTest + "\n" + outputTest + "\n" + pathTest + "\n" + stackTest + "\n" + completionTest + source.slice(last);
await writeFile(join(generated, "svg-input-bounded-svg.rs"), source);

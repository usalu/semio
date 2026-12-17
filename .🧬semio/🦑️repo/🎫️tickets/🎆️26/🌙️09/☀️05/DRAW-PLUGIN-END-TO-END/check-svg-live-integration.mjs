import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const stage = Bun.spawn([process.execPath, join(ticket, "stage-svg-bounded-live.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await stage.exited) process.exit(1);
const xml = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base";
const svg = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base";
const draw = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs";
const pairs = [
    [xml + "/🧬️schema/📸️snapshot/🦀️.rs", "live-xml-schema.rs", ["pub struct XmlAttr {", "pub enum XmlNode {", "pub struct XmlDocument {", "pub struct XmlDoctype {"]],
    [xml + "/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs", "live-xml-cursor.rs", ["pub enum XmlCursorStep {"]],
    [svg + "/🧬️schema/📸️snapshot/🧩️document/🦀️.rs", "live-svg-schema.rs", ["pub enum SvgAttributeValue {", "pub struct SvgLength {", "pub struct SvgPoint {", "pub struct SvgAttr {", "pub enum SvgNode {", "pub struct SvgDocument {"]],
    [svg + "/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🦀️.rs", "live-svg-input.rs", ["pub struct SvgXmlInputProgress {"]],
];
function declaration(text, needle) {
    const start = text.indexOf(needle);
    if (start < 0 || text.indexOf(needle, start + 1) >= 0) throw Error("changed declaration " + needle);
    const open = text.indexOf("{", start);
    if (open < 0) throw Error("missing declaration body " + needle);
    let depth = 0, quote = false, escape = false, comment = false;
    for (let i = open; i < text.length; i++) {
        const c = text[i], next = text[i + 1];
        if (comment) { if (c === "\n") comment = false; continue; }
        if (quote) { if (escape) escape = false; else if (c === "\\") escape = true; else if (c === '"') quote = false; continue; }
        if (c === "/" && next === "/") { comment = true; i++; continue; }
        if (c === '"') { quote = true; continue; }
        if (c === "{") depth++;
        if (c === "}" && --depth === 0) return text.slice(start, i + 1);
    }
    throw Error("unterminated declaration " + needle);
}
const originals = new Map();
for (const [live, generated, declarations] of pairs) {
    const original = await readFile(resolve(live), "utf8");
    originals.set(live, Bun.hash(original));
    const overlay = await readFile(join(out, generated), "utf8");
    for (const name of declarations) {
        if (declaration(original, name) !== declaration(overlay, name)) throw Error("public declaration changed: " + name);
    }
}
const input = await readFile(join(out, "live-svg-input.rs"), "utf8");
for (const method of ["initial_xml_stack_demand", "reserve_initial_xml_stack", "xml_stack_growth_demand", "grow_xml_stack", "xml_child_growth_demand", "grow_xml_children", "initial_xml_text_demand", "reserve_initial_xml_text", "xml_text_growth_demand", "grow_xml_text", "discard_pristine_tag_accumulator"]) {
    if (!input.includes("pub fn " + method + "(")) throw Error("missing input-owned cursor frontier " + method);
}
const snapshot = await readFile(join(out, "live-xml-snapshot-root.rs"), "utf8");
if (!snapshot.includes("XmlQuote, XmlRetireVec,")) throw Error("missing XML split-crate re-export");
for (const path of [xml + "/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml", svg + "/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"]) {
    const manifest = await readFile(resolve(path), "utf8");
    const dep = manifest.indexOf("semio-framework-value = ");
    if (dep < 0 || dep > manifest.indexOf("[dev-dependencies]")) throw Error("snapshot runtime value dependency missing: " + path);
}
const consumer = await readFile(resolve(draw), "utf8");
if (!consumer.includes("let mut root=parse_svg_xml(source)?.root;")) throw Error("Draw SVG ingress changed; reassess funding boundary");
if (!consumer.includes("pub fn from_svg_root(root:&mut Option<SvgNode>,id:&str)")) throw Error("Draw SVG root handoff changed");
const cursor = await readFile(join(out, "live-xml-cursor.rs"), "utf8");
if (!cursor.includes("return self.advance_with_reserved_open_stack(1)")) throw Error("reassess non-tag fallback funding");
if (!input.includes("self.pending = Some(document);") || !input.includes("SvgFundedInputTurn::Complete")) throw Error("missing original input completion custody");
const svgText = await readFile(join(out, "live-svg-text-snapshot.rs"), "utf8");
for (const name of ["SvgFundedInputTurn", "XmlCursorStep", "XmlStackAdvance", "XmlTagCaptureTurn", "XmlTagCaptureError", "XmlTagBuildTurn", "XmlTagBuffer", "XmlTagCommitTurn"]) if (!svgText.includes(name)) throw Error("missing SVG re-export: " + name);
for (const [live, hash] of originals) if (Bun.hash(await readFile(resolve(live), "utf8")) !== hash) throw Error("live file changed during check: " + live);
console.log("Public model declarations unchanged; input funding frontiers, completion custody and split re-exports present.");
console.log("KNOWN OPEN: Draw still calls eager parse_svg_xml; non-tag fallback, binder operations and full producer need original funding.");

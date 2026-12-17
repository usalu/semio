import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
let source = await readFile(join(ticket, "🗑️generated/xml-real-value.rs"), "utf8");
const once = (before, after) => {
    if (source.split(before).length !== 2) throw Error("changed retirement anchor: " + before);
    source = source.replace(before, after);
};
once("    pub struct XmlAttr {", "    #[derive(semio_framework_value::RetireOwned)]\n    pub struct XmlAttr {");
once("enum TagPhase {", "#[derive(semio_framework_value::RetireOwned)]\nenum TagPhase {");
once("pub enum XmlTagItem {", "#[derive(semio_framework_value::RetireOwned)]\npub enum XmlTagItem {");
once("pub struct XmlTagCapture {", "#[derive(semio_framework_value::RetireOwned)]\npub struct XmlTagCapture {");
once("pub struct XmlTagAccumulator {", "#[derive(semio_framework_value::RetireOwned)]\npub struct XmlTagAccumulator {");
const anchor = "/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n";
once(anchor, await readFile(join(ticket, "xml-tag-retirement-candidate.rs"), "utf8") + "\n" + anchor);
source += "\n" + await readFile(join(ticket, "xml-tag-real-retirement-test.rs"), "utf8");
await writeFile(join(ticket, "🗑️generated/xml-real-retirement.rs"), source);

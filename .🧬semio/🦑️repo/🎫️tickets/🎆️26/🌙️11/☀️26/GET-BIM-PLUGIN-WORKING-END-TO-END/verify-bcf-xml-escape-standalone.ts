import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "zbd-xml-escape", "tree");
const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🦀️.rs";
const fixture = join(source, dirname(path), "🧵️escape/🧫️cases.tsv");
function pinned(file: string, expected: string) {
  const data = readFileSync(file);
  if (createHash("sha256").update(data).digest("hex") !== expected) throw Error("XML stage changed: " + file);
  return data.toString("utf8");
}

const staged = pinned(join(source, path), "12085c022d980279e936c041d87f7ff8f7923e0ebb3247f652d26eb31cccfc5f");
pinned(fixture, "30970ce9176b725e5a43fe082ddba3be4c9acbd1aa5f07a1ae7c0a3ef351bc82");
const start = staged.indexOf("fn xml_escape_piece(");
const end = staged.indexOf("pub fn xml_document_to_text(", start);
const literal = 'include_str!("🧵️escape/🧫️cases.tsv")';
const code = staged.slice(start, end);
if (start < 0 || end <= start || code.split(literal).length !== 2) throw Error("XML escape test boundary changed");
const output = join(generated, "part21-values-standalone");
mkdirSync(output, { recursive: true });
const out = join(output, "bcf-xml-escape.rs");
writeFileSync(out, code.replace(literal, `include_str!(${JSON.stringify(fixture)})`));
console.log(out);

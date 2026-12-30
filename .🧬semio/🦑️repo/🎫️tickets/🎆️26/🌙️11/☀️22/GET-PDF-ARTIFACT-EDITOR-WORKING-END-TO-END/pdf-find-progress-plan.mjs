import {readFileSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const [editor, option] = process.argv.slice(2);
if (!editor || !["--check", "--apply"].includes(option)) throw Error("Provide the live PDF editor root and --check or --apply");
const fixture = resolve(editor, "🖼️page/🧪️tests/🔬️unit/🧪️view-controls.json");
const source = resolve(editor, "🖼️page/🧭️view-controls/🦀️.rs");
const [initial, scanned] = JSON.parse(readFileSync(join(import.meta.dirname, "pdf-find-progress-vectors.json"), "utf8"));
const input = readFileSync(fixture, "utf8");
const anchor = '  "status": [\n';
const line = row => "    { " + Object.entries(row).map(([field, value]) => JSON.stringify(field) + ": " + JSON.stringify(value)).join(", ") + " },\n";
const nextFixture = anchored(input, anchor, anchor + line(initial) + line(scanned));
JSON.parse(nextFixture);
const code = readFileSync(source, "utf8");
const root = "    let Some(search) = search else { return String::new() };\n";
const step = [
  "    if search.hits == 0 && !search.complete() {",
  "        if search.scanned == 0 {",
  "            return pick(locale, \"Searching…\", \"Suche läuft…\").to_string();",
  "        }",
  "        return format!(\"{} {} {} {} {}\", pick(locale, \"Searching,\", \"Suche läuft,\"), search.scanned,",
  "            pick(locale, \"of\", \"von\"), search.total, pick(locale, \"pages scanned\", \"Seiten durchsucht\"));",
  "    }",
].join("\n") + "\n";
const nextSource = anchored(code, root, root + step);
if (option === "--apply") {
  writeFileSync(fixture, nextFixture);
  writeFileSync(source, nextSource);
}
console.log("Prepared bilingual pending-search wording and the existing mounted fixture extension");

function anchored(contents, anchor, replacement) {
  if (contents.split(anchor).length !== 2 || contents.includes(replacement)) throw Error("The expected live anchor is missing, repeated or already changed");
  return contents.replace(anchor, () => replacement);
}

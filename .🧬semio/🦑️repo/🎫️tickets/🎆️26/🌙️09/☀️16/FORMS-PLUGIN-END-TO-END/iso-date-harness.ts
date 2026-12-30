/** 🧪️ Generates a standalone Rust executable from the ISO date owner's neutral fixture. */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const owner = join(workspace, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date");
const fixture = JSON.parse(await readFile(join(owner, "🧪️tests/cases.json"), "utf8")) as { cases: { text: string; kind?: string; serial1900?: number; serial1904?: number; error?: string }[] };
const cases = fixture.cases.map(row => {
  const text = JSON.stringify(row.text);
  if (row.error) return `    assert_eq!(parse_xlsx_iso_date(${text}).unwrap_err(), XlsxIsoDateError::${row.error === "invalid" ? "Invalid" : "Unsupported"}, ${text});`;
  return `    check(${text}, ${JSON.stringify(row.kind)}, ${row.serial1900!.toFixed(12)}, ${row.serial1904!.toFixed(12)});`;
}).join("\n");
const output = join(import.meta.dir, "🗑️generated");
await mkdir(output, { recursive: true });
await writeFile(join(output, "iso-date-harness.rs"), `#[path = ${JSON.stringify(join(owner, "🦀️.rs"))}]
mod iso_date;
use iso_date::{parse_xlsx_iso_date, XlsxIsoDateError, XlsxIsoEpoch, XlsxIsoValue};
fn check(text: &str, kind: &str, serial1900: f64, serial1904: f64) {
    let value = parse_xlsx_iso_date(text).unwrap();
    let actual = match value { XlsxIsoValue::Date(_) => "date", XlsxIsoValue::DateTime { .. } => "datetime", XlsxIsoValue::Time(_) => "time" };
    assert_eq!(actual, kind, "{text}");
    assert!((value.serial(XlsxIsoEpoch::Calendar1900) - serial1900).abs() < 1e-10, "{text} 1900");
    assert!((value.serial(XlsxIsoEpoch::Calendar1904) - serial1904).abs() < 1e-10, "{text} 1904");
}
fn main() {
${cases}
    println!("ISO date fixture: ${fixture.cases.length} cases passed");
}
`);

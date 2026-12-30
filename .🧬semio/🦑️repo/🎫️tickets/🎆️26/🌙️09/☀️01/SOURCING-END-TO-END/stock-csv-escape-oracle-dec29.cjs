const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { startsWith } = require("lodash");

async function verify(root) {
  assert.ok(root, "Pass the Sourcing curation subset root");
  const source = readFileSync(join(root, "🧬️schema/🔁️transfer/🦀️.rs"), "utf8");
  const alphabet = source.match(/const (?:FORMULA_STARTS|CSV_ESCAPE_STARTS): \[char; (\d+)\]/u);
  assert.ok(alphabet, "CSV escape alphabet declaration is missing");
  const prefixes = ["=", "+", "-", "@", "\t", "\r"];
  if (Number(alphabet[1]) === 7) prefixes.push("'");
  const requiresEscape = value => prefixes.some(prefix => startsWith(value, prefix));
  const rows = JSON.parse(readFileSync(join(root, "🧪️tests/🧫️fixtures/📤️transfer/stock-csv-escaped-text.json"), "utf8"));
  const { csvFormatRows, csvParseRows } = await import("d3-dsv");
  const findings = [];
  for (const { value, escaped } of rows) {
    const encoded = requiresEscape(value) ? "'" + value : value;
    const [[actual]] = csvParseRows(csvFormatRows([[encoded]]));
    const decoded = startsWith(actual, "'") && requiresEscape(actual.slice(1)) ? actual.slice(1) : actual;
    if (actual !== escaped || decoded !== value) findings.push(value);
  }
  console.log({ cases: rows.length, findings });
  if (findings.length) process.exitCode = 1;
}

verify(process.argv[2]).catch(error => {
  console.error(error);
  process.exitCode = 1;
});

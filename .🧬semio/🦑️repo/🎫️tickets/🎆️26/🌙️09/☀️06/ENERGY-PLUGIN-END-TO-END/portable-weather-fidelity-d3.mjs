/** 🌦️ Independent d3-dsv comparison of portable EPW canonical semantics. */
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {dirname, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(resolve(process.cwd(), "✏️s/package.json"));
const {csvParseRows} = await import(pathToFileURL(require.resolve("d3-dsv")).href);
const expected = JSON.parse(readFileSync(resolve(here, "portable-weather-fidelity.expected.json"), "utf8"));
const names = ["LOCATION", "DESIGN CONDITIONS", "TYPICAL/EXTREME PERIODS", "GROUND TEMPERATURES", "HOLIDAYS/DAYLIGHT SAVINGS", "COMMENTS 1", "COMMENTS 2", "DATA PERIODS"];

function semantics(text) {
  const lines = text.split(/\r\n|\n/u);
  if (lines.at(-1) === "") lines.pop();
  if (lines.length < 9 || lines.slice(0, 8).some(line => !line)) throw Error("expected eight headers and at least one record");
  const rows = lines.map(line => line === "" ? [[""]] : csvParseRows(line));
  if (rows.some((row, i) => row.length !== 1 || row[0].join(",") !== lines[i])) throw Error("quoted or multiline fields are outside the natural codec contract");
  const fields = rows.map(row => row[0]);
  if (names.some((name, i) => fields[i][0] !== name)) throw Error("header order or keyword differs");
  if (fields[0].length !== 10) throw Error("LOCATION must contain nine values");
  const period = fields[7];
  if (period.length < 3 || !/^\d+$/u.test(period[1]) || !/^\d+$/u.test(period[2])) throw Error("invalid period count or rate");
  const count = Number(period[1]), rate = Number(period[2]);
  if (!Number.isSafeInteger(count) || rate > 4294967295 || period.length !== 3 + count * 4) throw Error("invalid period shape or rate");
  const periods = Array.from({length: count}, (_, i) => period.slice(3 + 4 * i, 7 + 4 * i));
  const records = fields.slice(8).filter((_, i) => lines[i + 8].trim());
  if (!records.length || records.some(row => row.length !== 35)) throw Error("records must have exactly 35 fields");
  return {schema: expected.schema, location: fields[0].slice(1), textHeaders: lines.slice(1, 7), recordsPerHour: rate, periods, records};
}

function compare(text, path) {
  const actual = semantics(text);
  for (const key of Object.keys(expected)) {
    if (JSON.stringify(actual[key]) !== JSON.stringify(expected[key])) throw Error(path + ": " + key + " differs");
  }
  return true;
}

function check(path) {
  compare(readFileSync(path, "utf8"), path);
  console.log(path + ": d3-dsv matches expected canonical semantics");
}

const paths = process.argv.slice(2);
for (const path of paths.length ? paths : [resolve(here, "portable-weather-fidelity.epw")]) check(path);

if (!paths.length) {
  const text = readFileSync(resolve(here, "portable-weather-fidelity.epw"), "utf8");
  const lines = text.trimEnd().split("\n"), record = lines[8].split(",");
  for (let i = 0; i < 35; i++) {
    const fields = record.slice(), variant = lines.slice();
    fields[i] += "X";
    variant[8] = fields.join(",");
    let rejected = false;
    try { compare(variant.join("\n"), "mutated record"); } catch { rejected = true; }
    if (!rejected) throw Error("field " + (i + 1) + " was ignored");
  }
  for (let i = 0; i < 8; i++) {
    const variant = lines.slice();
    variant[i] += "X";
    let rejected = false;
    try { compare(variant.join("\n"), "mutated header"); } catch { rejected = true; }
    if (!rejected) throw Error("header " + (i + 1) + " was ignored");
  }
  compare(text.replace("DATA PERIODS,01,01,", "DATA PERIODS,1,1,").replaceAll("\n", "\r\n"), "canonical");
  console.log("35 field changes, 8 header changes and canonicalization: pass");
}

import { DateTime } from "luxon";
import { readFile } from "node:fs/promises";
const file = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date/🧪️tests/cases.json", import.meta.url);
const cases = JSON.parse(await readFile(file, "utf8")).cases;
const base1900 = DateTime.utc(1899, 12, 30), base1904 = DateTime.utc(1904, 1, 1);
let checked = 0;
for (const row of cases) {
  if (!row.kind) continue;
  const value = DateTime.fromISO(row.kind === "time" ? "2000-01-01T" + row.text : row.text, { zone: "utc", setZone: true });
  if (!value.isValid) throw new Error("Luxon refused " + row.text);
  const fraction = (value.hour * 3600000 + value.minute * 60000 + value.second * 1000 + value.millisecond) / 86400000;
  for (const [key, base] of [["serial1900", base1900], ["serial1904", base1904]]) {
    let actual = row.kind === "time" ? fraction : value.startOf("day").diff(base, "days").days + fraction;
    if (key === "serial1900" && actual >= 1 && actual < 61) actual -= 1;
    if (Math.abs(actual - row[key]) >= 1e-10) throw new Error(row.text + " " + key + " " + actual + " != " + row[key]);
    checked++;
  }
}
if (checked !== 18) throw new Error("unexpected fixture count " + checked);
console.log("Luxon checked " + checked + " independent epoch projections");

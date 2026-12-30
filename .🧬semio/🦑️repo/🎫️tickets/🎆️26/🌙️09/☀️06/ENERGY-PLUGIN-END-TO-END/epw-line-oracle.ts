import {csvParseRows} from "d3-dsv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️unit/🧫️fixtures/semantic-retention.json";

const rows = [...fixture.headers, ...fixture.records.map(row => row.join(","))];
const expected = [...fixture.headers.map(header => csvParseRows(header)[0]), ...fixture.records];
for (const variant of fixture.inputs) {
  const text = rows.map((row, index) => row +
    (variant.finalNewline || index < rows.length - 1 ? variant.endings[index % variant.endings.length] : "")).join("");
  const bytes = new TextEncoder().encode((variant.bom ? "\uFEFF" : "") + text);
  const observed = csvParseRows(new TextDecoder().decode(bytes));
  if (JSON.stringify(observed) !== JSON.stringify(expected)) throw new Error(variant.name);
  console.log(variant.name, fixture.headers.length, fixture.records.length, fixture.records[0]?.length);
}

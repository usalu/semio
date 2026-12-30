import { test, expect } from "bun:test";
import { csvParseRows } from "d3-dsv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📤️transfer/🔣️.json";
for (const row of fixture.parsed.filter(row => row.note.includes("quoted empty"))) {
  test(row.note, () => expect(csvParseRows(row.text)).toEqual(row.records));
}

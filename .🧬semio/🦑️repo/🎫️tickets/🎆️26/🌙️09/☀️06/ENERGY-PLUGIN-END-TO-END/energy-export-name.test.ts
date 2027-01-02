import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("download names agree with independent Unicode and Windows rules", () => {
  const data = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🧫️fixtures/export-name.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🧫️fixtures/export-name.schema.json", "utf8"));
  expect(new Ajv().validate(schema, data)).toBe(true);
  const bytes = new TextEncoder();
  const reserved = /^(con|prn|aux|nul|(com|lpt)[1-9¹²³])$/iu;
  for (const row of data.rows) {
    const letters = Array.from(row.source.repeat(row.repeat)).slice(0, data.maximumScalars)
      .map(letter => /[\p{Alphabetic}\p{Number}_-]/u.test(letter) ? letter : "-");
    let available = data.maximumStemBytes;
    const kept = letters.filter(letter => (available -= bytes.encode(letter).length) >= 0);
    const stem = kept.join("").replace(/^-+|-+$/gu, "") || "energy-model";
    const portable = reserved.test(stem) ? "energy-" + stem : stem;
    expect(portable).toBe(row.stem.repeat(row.expectedRepeat));
    expect(bytes.encode(portable + data.largestSuffix).length).toBeLessThanOrEqual(data.maximumFilenameBytes);
  }
});

test("normal model and surface exports share the portable stem", () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🦀️.rs", "utf8");
  expect(source.includes("stem.len() + letter.len_utf8() > 240")).toBe(true);
  expect(source.includes("'¹' | '²' | '³'")).toBe(true);
  expect(source.match(/let stem = file_stem\(name\);/gu)?.length).toBe(2);
});

/** ✂️ Checks the PDF crop-mark command against its neutral print fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const json = async file => JSON.parse(await readFile(join(editor, file), "utf8"));
const fixture = await json("⚙️engine/📤️export/🧪️tests/🗂️pages/crop-marks.json");
const validate = new Ajv().compile(await json("🎮️commands/📕️export-pdf/🧬️schema/🔣️.json"));
for (const { input } of fixture.cases) assert.ok(validate(input), JSON.stringify(input));
for (const input of fixture.invalid) assert.equal(validate(input), false, JSON.stringify(input));
console.log("PDF crop-mark options validate against the neutral print fixture.");

/** 🧪️ Cross-checks the neutral IDF inputs and localized diagnostic rendering. */
import {strict as assert} from "node:assert";
import iconv from "iconv-lite";
import {faultNotice} from "../../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/idf-admission.json";

const text = "Version,25.2;";
const signed = Buffer.concat([Buffer.from(fixture.utf8Signature), Buffer.from(text)]);
const invalid = Buffer.concat([Buffer.from(fixture.invalidUtf8), Buffer.from(text)]);
assert.equal(iconv.decode(signed, "utf8"), text);
assert.equal(new TextDecoder("utf-8", {fatal: true}).decode(signed), text);
assert.throws(() => new TextDecoder("utf-8", {fatal: true}).decode(invalid), TypeError);
assert.match(iconv.decode(invalid, "utf8"), /^\uFFFD/u);
assert.ok(text.endsWith(";") && !(text + fixture.trailingObject).trimEnd().endsWith(";"));

const params = {en: "IDF: object is missing its terminating semicolon", de: "IDF: ungültige Eingabe: fehlendes Semikolon"};
for (const locale of ["en", "de"] as const) {
  assert.deepEqual(faultNotice({code: fixture.malformedCode, params}, [], "normal", locale), {code: fixture.malformedCode, text: params[locale]});
}
console.log("PASS independent UTF-8 decoding and the renderer's two localized refusal values");

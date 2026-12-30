// 📦️ Re-derives the Pack-coded channel in the compiled-dependency fixture, preserving hostile byte layouts.
import { readFile } from "node:fs/promises";
import { encodePackValue, decodePackValue } from "@semio-tech/framework/packs";

const file = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🧫️fixtures/🔗️compiled-dependencies/🔣️.json";
const source = await readFile(file, "utf8"), fixture = JSON.parse(source);
const rows = fixture.rawCases;
if (rows.length !== 4 || rows[0].name !== "canonical-gis-descriptor" || !rows[0].accepted) throw Error("unexpected compiled-dependencies corpus");
const canonical = Buffer.from(rows[0].hex, "hex"), decoded = decodePackValue(canonical);
if (decoded.executionProtocol.appChannelVersion !== 26 || !canonical.equals(Buffer.from(encodePackValue(decoded)))) throw Error("fixture is not the expected canonical Pack value");
decoded.executionProtocol.appChannelVersion = 27;
const revised = Buffer.from(encodePackValue(decoded));
if (revised.length !== canonical.length) throw Error("canonical Pack length changed");
const difference = [];
for (let i = 0; i < canonical.length; i++) if (canonical[i] !== revised[i]) difference.push(i);
if (difference.length !== 1) throw Error("canonical Pack revision has an unexpected shape");
const offset = difference[0], key = Buffer.from("appChannelVersion"), keyOffset = canonical.lastIndexOf(key, offset);
if (keyOffset < 0 || offset - keyOffset > 32) throw Error("Pack change lost its version field context");
const context = canonical.subarray(keyOffset, offset + 2), relativeOffset = offset - keyOffset;
let output = source;
for (const row of rows) {
  const before = Buffer.from(row.hex, "hex"), index = before.indexOf(context);
  if (index < 0 || before.indexOf(context, index + 1) >= 0) throw Error(`version field is not unique: ${row.name}`);
  const after = Buffer.from(before); after[index + relativeOffset] = revised[offset];
  const oldLiteral = `"${row.hex}"`, newLiteral = `"${after.toString("hex")}"`;
  if (output.split(oldLiteral).length !== 2) throw Error(`fixture hex is not unique: ${row.name}`);
  output = output.replace(oldLiteral, newLiteral);
  if (row.accepted && decodePackValue(after).executionProtocol.appChannelVersion !== 27) throw Error("re-derived Pack did not decode at v27");
}
export const regeneratedFiles = { [file]: { before: source, after: output } };
console.log("validated 4 Pack fixture re-derivations; no files changed");

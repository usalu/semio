import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const writerPins = new Map([
  ["yd", "34fc1654ade6d8a99c5264cd98b34c531b3aa689e91e528d1e74999603bd675b"],
  ["wu", "dc852c6b577627e8af7fdde12520572f004ab48064552cc7a3cdd2f379b50a80"],
  ["wz", "4ca2c94f4c9a8ee3db94085865a46eb532a15e23b7d285f6474eb276e907af2c"],
]);
const stage = process.argv[2] ?? "";
const writerPin = writerPins.get(stage);
if (!writerPin || process.argv.length !== 3) throw Error("Select an exact pinned writer stage");

const part21 = "✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21";
const stageRoot = join(import.meta.dir, "🗑️generated", stage);
const output = join(import.meta.dir, "🗑️generated", "p21-" + stage + (stage === "yd" ? "-scalar" : ""));
const values = pinned(join(part21, "🔢️values", "🦀️.rs"), "fa1d5acd6ae22d2c1d7acc5600d1a8216e332e21431dbd1bc69a2d9e3805d691");
const model = pinned(join(part21, "📄️document-model", "🦀️.rs"), "02801115ba685579c266a0fad1999e4d19459466a295c3261e2c222f33105719");
const writer = pinned(join(stageRoot, "tree", part21, "✍️writer", "🦀️.rs"), writerPin);
const conversion = model.indexOf("/// 🧷️ Unsupported escapes are unsupported grammar;");
if (conversion < 0 || !model.slice(conversion).includes("impl From<Part21Error> for ValueError")) {
  throw Error("Unexpected document model error-conversion boundary");
}
const models = [standalone(values), standalone(model.slice(0, conversion))];

mkdirSync(output);
writeFileSync(join(output, "values.rs"), models[0]);
writeFileSync(join(output, "document.rs"), models[1]);
const retirementDerive = "#[derive(semio_framework_value::RetireOwned)]\n";
if (stage === "yd" && writer.split(retirementDerive).length !== 2) throw Error("Unexpected writer retirement derive");
const standaloneWriter = stage === "yd" ? writer.replace(retirementDerive, "") : writer;
if (/semio_framework_value::|value_derive::/.test(standaloneWriter)) throw Error("Unexpected dependency in the writer");
writeFileSync(join(output, "writer.rs"), standaloneWriter);
writeFileSync(join(output, "test.rs"), [
  "#![allow(dead_code)]",
  "use std::fmt;",
  "use std::fmt::Write as _;",
  "mod values;",
  "use values::*;",
  "mod document;",
  "use document::*;",
  "mod writer;",
  "",
].join("\n"));
console.log(JSON.stringify({ output, writerSource: writerPin, writerFixture: createHash("sha256").update(standaloneWriter).digest("hex"), retirementDeriveOmitted: stage === "yd" }));

function pinned(file: string, expected: string): string {
  const bytes = readFileSync(file);
  if (createHash("sha256").update(bytes).digest("hex") !== expected) {
    throw Error("Source changed: " + file);
  }
  return bytes.toString("utf8");
}

function standalone(source: string): string {
  const plain = source
    .replace(/^[ \t]*#\[(?:canonical_json|value)\([^\n]*\)\]\n/gm, "")
    .replace(/,\s*(?:semio_framework_value|value_derive)::[A-Za-z]+(?=,|\))/g, "");
  if (/semio_framework_value::|value_derive::/.test(plain)) {
    throw Error("Unexpected dependency in the writer's supporting model");
  }
  return plain;
}

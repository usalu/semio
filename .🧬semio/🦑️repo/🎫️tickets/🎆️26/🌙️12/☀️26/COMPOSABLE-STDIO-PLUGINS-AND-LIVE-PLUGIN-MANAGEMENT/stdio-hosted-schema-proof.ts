import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createHash, webcrypto } from "node:crypto";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
import { projectTrustedBootstrapCodecsV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import { trustedBootstrapProfileEncoding } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts";
import cases from "./stdio-hosted-schema.cases.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const hub = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/";
const files = [
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🦀️.rs",
  hub + "🧾️descriptor/🔍️descriptor-validation/🦀️.rs",
  hub + "🏗️loader/🧩️mixed-candidate/🦀️.rs",
  hub + "🧾️descriptor/📋️bundle-validation/🦀️.rs",
  hub + "🧪️tests/🔬️unit/🎭️fixture-harness/🦀️.rs",
  hub + "🧪️tests/🔬️unit/🎯️open-target-laws/🦀️.rs",
];
const [builder, trusted, mixed, profile, ...unit] = await Promise.all(files.map(path => Bun.file(new URL(path, workspace)).text()));
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", workspace))));
for (const source of [builder, trusted, mixed, profile, ...unit]) assert(!parser.parse(source)?.rootNode.hasError());
assert.match(builder!, /kind\.id == row\.id && kind\.schema == row\.schema/u);
for (const source of [trusted, mixed]) {
  assert.match(source!, /owned\.id == kind\.id && owned\.schema == kind\.schema/u);
  assert.match(source!, /hosted schema has no exact local codec/u);
}

const fixture = await Bun.file(new URL(hub + "🧪️tests/🧫️fixtures/🧬️stdio-gis-bootstrap/🔣️.json", workspace)).json();
const [base, gis, text] = await Promise.all(["stdioReceipts", "gisReceipts", "textReceipts"].map(key => Bun.file(new URL(fixture.sources[key], workspace)).json()));
const { codecs } = projectTrustedBootstrapCodecsV1(base, gis, [text]);
const bytes = trustedBootstrapProfileEncoding(fixture.profile, codecs);
assert.equal(createHash("sha256").update(bytes).digest("hex"), fixture.profile.generationId);
assert.equal(Buffer.from(await webcrypto.subtle.digest("SHA-256", bytes)).toString("hex"), fixture.profile.generationId);
const sections = profile!.match(/exact_codec_pairs\(&package\.native_codecs, &\[(?:[^\]]+)\]/gu) ?? [];
for (const [index, owner] of ["gis", "stdio", "stdio-text"].entries()) {
  const claimed = Array.from(sections[index]!.matchAll(/\("([^"]+)", "([^"]+)"\)/gu), match => [match[1], match[2]]);
  assert.deepEqual(claimed.sort(), codecs[owner].map(row => [row.artifactKind, row.artifactSchema]).sort());
}

using db = new Database(":memory:");
const query = db.query<{ include: number, accepted: number }, [string, number, number]>("select (?1 <> 'stdio.pdf') as include, (?1 <> 'stdio.pdf' and ?2 and not ?3) as accepted");
for (const row of cases) assert.deepEqual(query.get(row.schema, Number(row.localCodec), Number(row.duplicate)), {
  include: Number(row.include), accepted: Number(row.accepted),
});
console.log("Trusted default profile bytes, exact native owner pairs, and hosted PDF schema cases passed");

import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { readSiaSet, writeSiaSet } from "../../../../../../../✏️s/🔌️plugins/📑️tender/formats/sia-set.ts";

const root = new URL("./🗑️generated/set-cross/", import.meta.url);
const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/formats/tests/sia-set.json", import.meta.url);
const { document, parts } = JSON.parse(readFileSync(fixture, "utf8"));
const long = { ...document, client: "Gemeinde Zürich. ".repeat(6000) };
const external = revise(document, { regular: { price: 123.45 } });
const revised = revise(external, {
  regular: { price: 234.56 },
  reduced: { quantity: 0.375 },
});

function revise(base, patches) {
  return { ...base, items: base.items.map((row) => ({ ...row, ...patches[row.id] })) };
}

function write(name, bytes) {
  writeFileSync(new URL(name, root), bytes);
}

function read(name) {
  return new Uint8Array(readFileSync(new URL(name, root)));
}

async function check(name, expected) {
  const visited = [];
  assert.deepEqual(await readSiaSet(read(name), undefined, (path, rate, part) => {
    visited.push({ name: path, rate, codes: part.items.filter(({ kind }) => kind === "item").map(({ code }) => code) });
  }), expected, name);
  assert.deepEqual(visited, parts.map(({ name, rate, codes }) => ({ name, rate, codes })), name);
  console.log("Browser reopened", name);
}

if (process.argv[2] === "generate") {
  mkdirSync(root, { recursive: true });
  const crates = "../../../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/";
  const rust = "/📦️packages/🦀️rust";
  write("Cargo.toml", `[package]
name = "set-cross"
version = "0.1.0"
edition = "2021"

[workspace]

[[bin]]
name = "set-cross"
path = "../../set-cross.rs"

[dependencies]
semio-tender-sia = { path = "${crates}sia${rust}" }
semio-tendering = { path = "${crates}tendering${rust}" }
`);
  for (const [name, value] of Object.entries({ document, long, external, revised })) {
    write(name + ".json", JSON.stringify(value));
  }
  write("browser.sia.zip", writeSiaSet(document));
  write("browser-long.sia.zip", writeSiaSet(long));
} else if (process.argv[2] === "verify") {
  for (const runtime of ["browser", "native"]) {
    await check(runtime + ".sia.zip", document);
    await check(runtime + "-long.sia.zip", long);
    await check(runtime + "-external.sia.zip", external);
    await check(runtime + "-revised.sia.zip", revised);
    await assert.rejects(readSiaSet(read(runtime + "-bad.sia.zip")), /wire records/u);
  }
} else {
  throw new Error("Provide generate or verify");
}

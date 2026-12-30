import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const plugin = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const { prepareOrder } = await import(new URL("inspection.ts", plugin));
const { gaebOrders, readXml } = await import(new URL("formats/xml.ts", plugin));
const out = new URL("🗑️generated/cross-order/", import.meta.url);
const artifacts = "🗿️artifacts/";
const fixture = (name) => JSON.parse(readFileSync(new URL("🧪️tests/" + name + ".json", plugin), "utf8"));
const read = (name) => readFileSync(new URL(name + ".x86", out), "utf8");
const write = (name, value) => writeFileSync(new URL(name, out), value);
const order = fixture("order-exchange");
const single = fixture("cases").document;
const mixed = structuredClone(single);
mixed.items[1].id = "glass|ür";
mixed.items[2].id = "quality/check";
mixed.items[2].tax = 2.6;
const revised = structuredClone(mixed);
revised.items[1].description += "\nNachtrag & Prüfung";
revised.items[1].price = 9.91;
const fileDate = "2026-04-29";

function check(name, expected) {
  const reopened = readXml(read(name));
  assert.deepEqual(reopened, expected, name);
  assert.deepEqual(gaebOrders.get(reopened)?.order, order, name);
}

if (process.argv[2] === "prepare") {
  mkdirSync(out, { recursive: true });
  for (const [name, doc] of [["single", single], ["mixed", mixed]]) {
    const source = prepareOrder(doc, order).replace(/(<GAEBInfo>[\s\S]*?<Date>)\d{4}-\d{2}-\d{2}(<\/Date>)/u, "$1" + fileDate + "$2");
    assert.ok(source.includes("<Date>" + fileDate + "</Date>"));
    write("browser-" + name + ".x86", source);
    check("browser-" + name, doc);
  }
  const foreign = read("browser-single")
    .replace(/^<!--semio-tender-v2:[^\n]*\n/mu, "")
    .replace("</AwardInfo>", "<!-- retain foreign conditions --><AcceptType>Abnahme vor Ort</AcceptType></AwardInfo>")
    .replace(/(<ContrDate>\d{4}-\d{2}-\d{2})<\/ContrDate>/u, "$1+02:00</ContrDate>");
  assert.notEqual(foreign, read("browser-single"));
  write("browser-foreign.x86", foreign);
  write("expected.json", JSON.stringify({ order, single, mixed, revised, fileDate }, null, 2) + "\n");
  const dependency = (name) => JSON.stringify(fileURLToPath(new URL(artifacts + name + "/📦️packages/🦀️rust/", plugin)));
  write("Cargo.toml", [
    "[package]", 'name = "cross-x86"', 'version = "0.1.0"', 'edition = "2021"',
    "", "[workspace]", "", "[[test]]", 'name = "cross_x86"', 'path = "../../cross-x86.rs"',
    "", "[dependencies]", "semio-tender-gaeb = { path = " + dependency("gaeb") + " }",
    "semio-tendering = { path = " + dependency("tendering") + " }",
    'serde_json = { version = "1", features = ["float_roundtrip"] }', "",
  ].join("\n"));
} else if (process.argv[2] === "verify") {
  check("native-single", single);
  check("native-mixed", mixed);
  check("native-revised", revised);
  assert.equal(read("native-foreign"), read("browser-foreign"));
  assert.deepEqual(gaebOrders.get(readXml(read("native-foreign")))?.order, order);
  console.log("Browser reopened native single-rate, mixed-rate, revised and foreign orders");
} else {
  throw Error("Use prepare or verify");
}

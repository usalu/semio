import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const generated = new URL("./🗑️generated/", import.meta.url);
function frozen(name: string, pin: string, suffix: string): string {
  const dir = new URL(name + "/", generated);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
  const row = JSON.parse(bytes.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
  const content = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(content, "hex")).toBe(row.after);
  return content.toString();
}
const native = (suffix: string) => frozen("bim-pane-disabled-boundary-native-custody",
  "e6cc65011e738deaf71da1bcf9d048f76740a9eb80aa7c459256aab14472571e", suffix);
const changed = (suffix: string) => frozen("bim-pane-native-lifecycle-event-label-stage",
  "790e127b7005e18b30f91e206db549e5442118c159edafea4d70e3862d16dfb7", suffix);

test("native diagnostic dispatch has exactly one canonical label for every WIT event", async () => {
  const wit = native("/📜️events.wit");
  const variants = [...wit.split("variant event {")[1].split("}")[0].matchAll(/^\s*([a-z][a-z-]+)(?:\([a-z][a-z-]+\))?,\s*$/gm)].map(([, tag]) => tag);
  const exports = changed("/🎭️exports/🦀️.rs");
  const label = exports.split("fn event_label")[1].split("\n")[0];
  const pairs = [...label.matchAll(/Event::(\w+)(?:\(_\))?\s*=>\s*"([a-z-]+)"/g)].map(([, host, wire]) => [wire, host]);
  expect(variants).toContain("pane-poll-lifecycle");
  expect(pairs).toContainEqual(["pane-poll-lifecycle", "PanePollLifecycle"]);
  expect(pairs).toHaveLength(variants.length);

  using db = new Database(":memory:");
  db.exec("CREATE TABLE expected (wire TEXT PRIMARY KEY, host TEXT NOT NULL); CREATE TABLE found (wire TEXT PRIMARY KEY, host TEXT NOT NULL)");
  const expected = db.query("INSERT INTO expected VALUES (?, ?)");
  const found = db.query("INSERT INTO found VALUES (?, ?)");
  for (const tag of variants) {
    expected.run(tag, tag.split("-").map(term => term[0].toUpperCase() + term.slice(1)).join(""));
  }
  for (const [wire, host] of pairs) found.run(wire, host);
  expect(db.query("SELECT * FROM expected EXCEPT SELECT * FROM found").all()).toEqual([]);
  expect(db.query("SELECT * FROM found EXCEPT SELECT * FROM expected").all()).toEqual([]);

  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const tree = parser.parse("fn event_label" + label);
  expect(tree?.rootNode.hasError()).toBe(false);
  tree?.delete();
});

test("lifecycle stays disabled in the owned and direct WIT ingress paths", () => {
  const lift = changed("/🎟️event-lift/🦀️.rs");
  expect(lift).toContain('"pane-poll-lifecycle" => return Err(outside()),');
  expect(lift).toContain('"pane-refresh" => ev::Event::PaneRefresh(pane_refresh(val)?),');
  const bridge = native("/🪢️bridge/🦀️.rs");
  const denial = bridge.indexOf('return Err(staging_fault("pane lifecycle poll ingress disabled")');
  expect(denial).toBeGreaterThan(0);
  expect(bridge.indexOf("PENDING_EVENTS.with", denial)).toBeGreaterThan(denial);
});

test("disabled refresh refuses owned decode and direct kernel conversion", async () => {
  const stage = (suffix: string) => frozen("bim-pane-native-refresh-ingress-gate-stage",
    "fdf7392b8fa94ccc8ddd6f6eb5385b396fdac8428f75f7922bfc69defdb45ca4", suffix);
  const lift = stage("/🎟️event-lift/🦀️.rs");
  const bridge = stage("/🪢️bridge/🦀️.rs");
  expect(lift).toContain("const PANE_REFRESH_OWNED_INGRESS_ENABLED: bool = false;");
  expect(lift).toMatch(/"pane-refresh" => \{\s+if !PANE_REFRESH_OWNED_INGRESS_ENABLED \{ return Err\(outside\(\)\); \}\s+ev::Event::PaneRefresh\(pane_refresh\(val\)\?\)/);
  expect(lift).toContain('assert!(pane_refresh(&DslValue::from(&wire["val"])).is_ok());');
  expect(lift).toContain("assert!(event_from_value(&DslValue::from(&wire)).is_err());");
  const directGate = bridge.indexOf('return Err(staging_fault("pane refresh poll ingress disabled")');
  expect(directGate).toBeGreaterThan(0);
  expect(bridge.indexOf("map(wit_event_to_kernel)", directGate)).toBeGreaterThan(directGate);
  expect(bridge.indexOf("PENDING_EVENTS.with", directGate)).toBeGreaterThan(directGate);

  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  for (const source of [lift, bridge]) {
    const tree = parser.parse(source);
    expect(tree?.rootNode.hasError()).toBe(false);
    tree?.delete();
  }
});

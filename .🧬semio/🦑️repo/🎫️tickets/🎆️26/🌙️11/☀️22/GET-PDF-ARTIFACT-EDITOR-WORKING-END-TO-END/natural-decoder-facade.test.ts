import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import Ajv from "ajv";
import fixture from "./natural-decoder-facade.json" with { type: "json" };

test("TXT natural decoder names resolve through the public plugin root facade", async () => {
  const valid = new Ajv({ strict: true }).compile({ type: "object", additionalProperties: false, required: ["version", "facade", "consumer", "symbols"], properties: { version: { const: 1 }, facade: { type: "string" }, consumer: { type: "string" }, symbols: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string" } } } });
  expect(valid(fixture)).toBe(true);
  const { default: Parser } = await import("web-tree-sitter");
  await Parser.init();
  const grammar = await Parser.Language.load(resolve(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", process.cwd())), "out/tree-sitter-rust.wasm"));
  const parser = new Parser();
  parser.setLanguage(grammar);
  const facade = parser.parse(readFileSync(resolve(fixture.facade), "utf8"));
  const consumer = parser.parse(readFileSync(resolve(fixture.consumer), "utf8"));
  const db = new Database(":memory:");
  try {
    const rootUses = facade.rootNode.namedChildren.filter(node => node.type === "use_declaration" && /^pub\s+use\s+app::\{/u.test(node.text));
    const imports = consumer.rootNode.namedChildren.filter(node => node.type === "use_declaration" && /^use\s+semio_plugin::\{/u.test(node.text));
    expect(rootUses.length).toBeGreaterThan(0);
    expect(imports).toHaveLength(1);
    db.exec("create table names(side text, name text)");
    const add = db.query("insert into names values (?, ?)");
    for (const [side, text] of [["facade", rootUses.map(node => node.text).join(" ")], ["consumer", imports[0]!.text]] as const) {
      for (const word of text.match(/[A-Za-z_][A-Za-z_0-9]*/gu) ?? []) add.run(side, word);
    }
    const count = db.query<{n:number}, [string,string]>("select count(*) n from names where side=?1 and name=?2");
    for (const symbol of fixture.symbols) {
      expect(count.get("facade", symbol)?.n, symbol).toBe(1);
      expect(count.get("consumer", symbol)?.n, symbol).toBe(1);
    }
  } finally { db.close(); facade.delete(); consumer.delete(); parser.delete(); }
});

import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixture from "./ui-frozen-table-contract.json";

const ui = "🧰️framework/🔨️modules/🖱️ui/🧬️contract";
const fields = readFileSync(ui + "/🧩️component/🧾️fields/🦀️.rs", "utf8");
const { types: declarations } = JSON.parse(readFileSync(ui + "/🧬️schema/🟦️projection/🧬️schema/🔣️.json", "utf8"));

test("frozen panes belong to table fields and preserve distinct tree item slots", () => {
  for (const component of [fixture.table, fixture.tree]) {
    const row = fields.match(new RegExp("\\$visitor!\\(" + component + " \\{([^}]+)\\}\\)"));
    expect(row).not.toBeNull();
    const pairs = [...row![1]!.matchAll(/(\d+) => ([a-z_]+):/gu)].map(match => [Number(match[1]), match[2]!] as const);
    const slots = new Map(pairs);
    expect(slots.size).toBe(pairs.length);
    const entry = declarations.find((value: { name: string }) => value.name === component);
    const parsed = ts.createSourceFile(component + ".ts", entry.typescript, ts.ScriptTarget.Latest, true);
    const alias = parsed.statements.find(ts.isTypeAliasDeclaration);
    expect(alias && ts.isTypeLiteralNode(alias.type)).toBe(true);
    const names = (alias!.type as ts.TypeLiteralNode).members.filter(ts.isPropertySignature).map(prop => prop.name.getText(parsed));
    for (const prop of fixture.properties) {
      expect(names.includes(prop.typescript)).toBe(component === fixture.table);
      if (component === fixture.table) expect(slots.get(prop.slot)).toBe(prop.rust);
      else expect(slots.get(prop.slot)).toBe(fixture.treeSlots[String(prop.slot) as keyof typeof fixture.treeSlots]);
    }
  }
});

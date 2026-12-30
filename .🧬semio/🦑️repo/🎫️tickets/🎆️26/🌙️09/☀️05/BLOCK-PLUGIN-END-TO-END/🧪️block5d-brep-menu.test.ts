import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
const root = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const source = readFileSync(root + "🦀️.rs", "utf8");
const fixture = JSON.parse(readFileSync(root + "🧪️tests/🖱️context-menu/🧫️fixtures/🔣️.json", "utf8"));

test("the live empty-space menu groups the real original-media picker under the row cap", () => {
  const valid = new Ajv2020().compile({ type: "object", required: ["menuRows", "languages"], properties: { menuRows: { const: 9 }, languages: { type: "object", required: ["en", "de"] } } });
  expect(valid(fixture)).toBe(true);
  const start = source.indexOf("fn block5d_context_menu");
  const menu = source.slice(start, source.indexOf("return export_menu(menu, labels, view_state).build();", start));
  const group = menu.match(/\.submenu\("import", LocalizedLabel::native\("([^"]+)", "([^"]+)"\).*?\|submenu\| (.*?)\)\)\s*\n/);
  expect(group).not.toBeNull();
  expect([group![1], group![2]]).toEqual([fixture.languages.en.importGroup, fixture.languages.de.importGroup]);
  expect([...group![3]!.matchAll(/(?:command\(|\.command\()"([^"]+)"/g)].map(match => match[1])).toEqual(["openImportMesh", "openImportSnapshot", "openImportBrep"]);
  const top = menu.slice(menu.indexOf("let menu = menu")).replace(group![0], "");
  expect((top.match(/\.item\(command\(/g) ?? []).length + 2).toBeLessThanOrEqual(fixture.menuRows);
  expect(source).toContain("CommandDefinition::bounded_catalog(\"openImportBrep\", LocalizedLabel::native(\"" + fixture.languages.en.importBrep + "\", \"" + fixture.languages.de.importBrep + "\")");
  expect(source).toContain("command.required_host_ingress = Some(semio_framework::manifest::HostIngress::OriginalMedia)");
  expect(source).toContain("original.tool_id == \"openImportBrep\" && original.command.command_id() == \"openImportBrep\"");
});

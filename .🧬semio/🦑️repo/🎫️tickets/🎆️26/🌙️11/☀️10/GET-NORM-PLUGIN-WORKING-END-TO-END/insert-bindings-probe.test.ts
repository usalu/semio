import { test, expect } from "bun:test";
import { readFileSync, readdirSync, existsSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
const root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm";
const fixture = JSON.parse(readFileSync(join(root, "🧪️tests/🧫️fixtures/📥️insert-bindings/🧫️cases/🔣️.json"), "utf8"));
const declaration = /InsertItemRule\s*\{\s*path:\s*"([^"]+)",\s*kind:\s*"([^"]+)",\s*selectors:\s*&\[([^\]]*)\],\s*index:\s*"([^"]+)",\s*item:\s*"([^"]+)"/g;
const walk = (d: string): string[] => readdirSync(d, { withFileTypes: true }).flatMap(e => { const p = join(d, e.name); return e.isDirectory() ? walk(p) : e.name.endsWith(".rs") && p.includes("🧭️edit-rules") ? [p] : []; });
const actual = walk(join(root, "🗿️artifacts")).flatMap(p => [...readFileSync(p, "utf8").matchAll(declaration)].map(m => ({ source: relative(root, p), path: m[1], kind: m[2], selectors: [...m[3].matchAll(/SelectorKey::(?:Id|Index)\("([^"]+)"\)/g)].map(i => i[1]), index: m[4], item: m[5] })));
test("probe", () => {
  const key = (r: any) => r.source + ":" + r.path;
  const a = new Map(actual.map(r => [key(r), r])), f = new Map(fixture.rules.map((r: any) => [key(r), r]));
  const out: any = { actual: actual.length, fixture: fixture.rules.length, uniqueActual: a.size, missingInFixture: [...a.keys()].filter(k => !f.has(k)), staleInFixture: [...f.keys()].filter(k => !a.has(k)), changed: [] as string[], noSchema: [] as string[] };
  for (const [k, r] of f as any) { const x: any = a.get(k); if (x && JSON.stringify([x.kind, x.selectors, x.index, x.item]) !== JSON.stringify([r.kind, r.selectors, r.index, r.item])) out.changed.push(k); if (!existsSync(join(root, r.schema))) out.noSchema.push(r.schema); }
  writeFileSync(join("/Users/ueli/Documents/semio", ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/insert-bindings/probe.json"), JSON.stringify(out, null, 1));
  expect(1).toBe(1);
});

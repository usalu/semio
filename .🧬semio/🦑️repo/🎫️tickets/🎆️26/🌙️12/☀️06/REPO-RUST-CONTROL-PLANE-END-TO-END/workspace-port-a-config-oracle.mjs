import { readFileSync, writeFileSync } from "node:fs";
const source = readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📝️derived-config/🟦️.ts", "utf8");
const grab = (from, to) => source.slice(source.indexOf(from), source.indexOf(to, source.indexOf(from)));
const text = [grab("const QUICK_OVERRIDES", "function normalize"), grab("function normalize", "/** 📚"), grab("export function deriveNextest", "export function nextestProblems")].join("\n");
const dir = new URL("./🗑️generated/", import.meta.url);
import { mkdirSync } from "node:fs";
mkdirSync(dir, { recursive: true });
writeFileSync(new URL("derive-nextest.ts", dir), text);
const { deriveNextest } = await import(new URL("derive-nextest.ts", dir).href);
const base = "[profile.default]\nslow = 1\n\n[profile.quick]\nfast = true\n";
const cases = [
  [base, base], [base, base + "\n[[profile.quick.overrides]]\nfilter = 'a'\n"], [base + "\n", base + "\n\n[[profile.quick.overrides]]\nfilter = 'a'\n\n[[profile.quick.overrides]]\nfilter = 'b'\n\n\n"],
  [base, "unrelated\n[[profile.quick.overrides]]\nx = 1\n"], [base, "  [[profile.quick.overrides]]\nx = 1\n"], [base.replaceAll("\n", "\r\n"), base + "[[profile.quick.overrides]]\r\nx = 2\r\n"],
  [base, base.replaceAll("\n", "\r\n") + "\r\n[[profile.quick.overrides]]\r\nx = 3\r\n"], ["", "[[profile.quick.overrides]]\nx = 4\n"], [base, ""],
].map(([root, scope]) => ({ root, scope, expected: deriveNextest(root, scope) }));
writeFileSync(process.argv[2], JSON.stringify(cases, null, 1) + "\n");
console.log(cases.length, JSON.stringify(cases[2].expected));

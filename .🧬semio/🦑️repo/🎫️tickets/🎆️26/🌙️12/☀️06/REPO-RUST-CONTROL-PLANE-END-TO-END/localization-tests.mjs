import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const apply = process.argv[2] === "apply";
const cats = [];
const walk = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.isSymbolicLink() || ["node_modules", "target", ".git", "🗑️generated", ".cache", ".r"].includes(e.name)) continue; const p = join(d, e.name); if (e.isDirectory()) walk(p); else cats.push(p); } };
walk(join(process.cwd(), "🧰️framework"));
const catalogs = cats.filter((p) => /📖️texts\/🔣️\.json$/u.test(p));
const mine = new Set(); { const tr = JSON.parse(readFileSync(join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/localization-translations.json"), "utf8")); for (const [en, v] of Object.entries(tr)) mine.add((v.en ?? en).replace(/\{\{/gu, "{").replace(/\}\}/gu, "}")); }
const entries = [];
for (const p of catalogs) { try { const d = JSON.parse(readFileSync(p, "utf8")); if (!d.messages) continue; for (const [k, v] of Object.entries(d.messages)) if (k.includes(".") && typeof v.en === "string") if (mine.has(v.en.replace(/\{\{/gu, "{").replace(/\}\}/gu, "}"))) entries.push({ k, slug: k.slice(k.indexOf(".") + 1), en: v.en.replace(/\{\{/gu, "{").replace(/\}\}/gu, "}") }); } catch {} }
const isTest = (p) => /\/🧪️tests\/|\.test\.ts$/u.test(p);
let sourceText = ""; for (const p of cats) if (/\.(ts|mjs|cjs)$/u.test(p) && !isTest(p) && !/📖️texts\//u.test(p)) sourceText += readFileSync(p, "utf8") + "\n";
const tests = cats.filter((p) => /\.(ts|mjs)$/u.test(p) && /\/🧪️tests\/|\.test\.ts$/u.test(p));
const pieces = (en) => en.split(/\{[A-Za-z_]\w*\}/u).map((s) => s.trim()).filter(Boolean);
const lookup = (lit) => {
  const slugs = new Set();
  for (const e of entries) { const ps = pieces(e.en); if (e.en === lit || (ps.length > 0 && ps[0] === lit.trim()) || (lit.length >= 12 && e.en.includes(lit))) slugs.add(e.slug); }
  return slugs;
};
const re = /(\.toThrow(?:Error)?\()("(?:[^"\\\n]|\\.)*")/gu;
let changed = 0, unresolved = 0;
for (const f of tests) {
  let text = readFileSync(f, "utf8"), touched = false;
  const next = text.replace(re, (all, head, lit) => {
    const value = JSON.parse(lit);
    if (value.length < 8 || sourceText.includes(lit) || sourceText.includes(lit.slice(1, -1)) || /^[a-z0-9.-]+$/u.test(value)) return all;
    const s = lookup(value);
    if (s.size === 1) { touched = true; changed++; return head + JSON.stringify([...s][0]); }
    if (s.size > 1) { unresolved++; console.log("AMBIG", f.slice(-70), value.slice(0, 70), [...s].slice(0, 3).join("|")); }
    return all;
  });
  if (apply && touched) { if (readFileSync(f, "utf8") !== text) { console.log("changed during", f); continue; } writeFileSync(f, next); }
}
console.log({ catalogs: catalogs.length, entries: entries.length, tests: tests.length, changed, unresolved });

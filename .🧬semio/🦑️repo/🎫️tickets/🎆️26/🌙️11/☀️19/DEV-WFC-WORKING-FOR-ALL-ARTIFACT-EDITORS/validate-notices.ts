import {readFileSync, readdirSync, statSync} from "node:fs";
import {join} from "node:path";
import {validateFaultNotices} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🛂️manifest/🟦️.ts";
const A = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/", E = "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const FILL2 = "◻️2d" + E + "🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs", FILL3 = "🧊️3d" + E + "🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs";
const FILL_GRID2D = "🔲️grid2d" + E + "🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs";
const STR = String.raw`"((?:[^"\\]|\\.)*)"`;
const LITERAL = new RegExp(String.raw`\(\s*(?:${STR}|([A-Za-z_][\w:]*))\s*,\s*LocalizedLabel::native\(\s*${STR}\s*,\s*${STR}\s*\)\s*\)`, "g");
const REFUSAL = new RegExp(String.raw`notice:\s*${STR}\s*,\s*en:\s*${STR}\s*,\s*de:\s*${STR}`, "g");
const EDITORS: Record<string, string[]> = {
  "🖼️bitmap": ["🖼️bitmap" + E + "📝️artifact-editor/🦀️.rs"],
  "🔲️grid2d": ["🔲️grid2d" + E + "🦀️.rs", FILL_GRID2D],
  "🧱️grid3d": ["🧱️grid3d" + E + "🦀️.rs"],
  "◻️2d": ["◻️2d" + E + "🧭️dispatch-and-artifact-editor/🦀️.rs", FILL2],
  "🧊️3d": ["🧊️3d" + E + "🔗️graph-view-and-editor/🦀️.rs", FILL3],
};
const walk = (dir: string): string[] => readdirSync(dir).flatMap((name) => {
  const p = join(dir, name);
  if (name === "target" || name === "node_modules" || name.includes("🧪") || name.includes("test")) return [];
  return statSync(p).isDirectory() ? walk(p) : name.endsWith(".rs") ? [p] : [];
});
const consts = new Map<string, string>();
for (const f of walk(A)) for (const m of readFileSync(f, "utf8").matchAll(/const\s+(\w+)\s*:\s*&str\s*=\s*"([^"]+)"/g)) consts.set(m[1], m[2]);
const unescape = (s: string) => s.replace(/\\(.)/g, "$1");
let failed = false;
for (const [editor, files] of Object.entries(EDITORS)) {
  const rows: { code: string; label: { native: { en: string; de: string }; reuse: { en: string; de: string } } }[] = [];
  let literal = 0, refusal = 0;
  for (const file of files) {
    const s = readFileSync(A + file, "utf8");
    const start = s.indexOf("fn fault_notices");
    const body = start < 0 ? "" : s.slice(start, s.indexOf("\n    }\n", start));
    for (const m of body.matchAll(LITERAL)) {
      const code = m[1] !== undefined ? unescape(m[1]) : consts.get(m[2].split("::").pop()!) ?? m[2];
      const label = { en: unescape(m[3]), de: unescape(m[4]) };
      rows.push({ code, label: { native: label, reuse: label } }); literal++;
    }
    for (const m of s.matchAll(REFUSAL)) {
      const label = { en: unescape(m[2]), de: unescape(m[3]) };
      rows.push({ code: unescape(m[1]), label: { native: label, reuse: label } }); refusal++;
    }
  }
  const seen = new Set<string>(), dups = new Set<string>(), empty: string[] = [];
  for (const r of rows) {
    if (seen.has(r.code)) dups.add(r.code); seen.add(r.code);
    if (!r.label.native.en.trim() || !r.label.native.de.trim()) empty.push(r.code);
  }
  let verdict: unknown;
  try { verdict = validateFaultNotices(rows as never); } catch (e) { verdict = String(e); }
  const errors = Array.isArray(verdict) ? verdict : [];
  console.log(`${editor} rows=${rows.length} (literal ${literal}, refusal ${refusal})`);
  console.log(`  duplicates: ${dups.size ? [...dups].join(", ") : "none"}`);
  console.log(`  empty texts: ${empty.length ? empty.join(", ") : "none"}`);
  const syntax = errors.filter((e) => e.rule === "syntax").map((e) => e.code);
  console.log(`  validator errors: ${errors.length} (${syntax.length} syntax${syntax.length ? ": " + syntax.slice(0, 3).join(", ") + ", ..." : ""})${typeof verdict === "string" ? " " + verdict : ""}`);
  if (rows.length === 0) { console.log("  FAIL: no rows"); failed = true; }
}
process.exit(failed ? 1 : 0);

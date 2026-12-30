import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { pathToFileURL } from "node:url";
const unescape = body => body.replace(/\\(?:u\{([0-9a-fA-F]+)\}|u([0-9a-fA-F]{4})|x([0-9a-fA-F]{2})|(.))/gsu, (all, brace, four, two, plain) => brace !== undefined ? String.fromCodePoint(parseInt(brace, 16)) : four !== undefined ? String.fromCharCode(parseInt(four, 16)) : two !== undefined ? String.fromCharCode(parseInt(two, 16)) : plain);
const root = process.argv[2];
const m = await import(pathToFileURL(root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📥️inference/🟨️.mjs").href);
const DIRS = ["import.meta.dirname", "import.meta.dir", "dirname(fileURLToPath(import.meta.url))"];
const literal = text => { const q = text[0]; if (!"\"'`".includes(q) || q === undefined) return; const end = text.indexOf(q, 1); if (end < 0) return; const f = text.slice(1, end); if (q === "`" && f.includes("${")) return; return [f, text.slice(end + 1)]; };
const argument = text => { let d = 0; for (let i = 0; i < text.length; i++) { const c = text[i]; if (c === "(") d++; else if (c === ")") { if (d === 0) return text.slice(0, i); d--; } } return text; };
function urls(source) {
  const found = [];
  if (!["import.meta.url", "import.meta.dir"].some(o => source.includes(o))) return found;
  for (let at = source.indexOf("new URL("); at >= 0; at = source.indexOf("new URL(", at + 1)) { const rest = source.slice(at + 8, at + 4000); const l = literal(rest.trimStart()); if (!l) continue; const after = l[1].trimStart(); if (after.startsWith(",") && argument(after.slice(1)).includes("import.meta.url") && !l[0].includes(":") && !l[0].startsWith("/")) found.push(l[0]); }
  for (const call of ["join(", "resolve("]) for (let at = source.indexOf(call); at >= 0; at = source.indexOf(call, at + 1)) {
    if (at > 0 && /[\p{L}\p{N}_$]/u.test(source[at - 1])) continue;
    const start = source.slice(at + call.length, at + call.length + 2000).trimStart(); const NS = /^[A-Za-z_$][A-Za-z0-9_$]*\./; const bare = s => s.replace(NS, ""); let own = bare(start); if (own.startsWith("dirname(")) own = "dirname(" + bare(own.slice(8).trimStart()); else own = start; const dir = DIRS.find(d => own.startsWith(d)); if (!dir) continue; let rest = own.slice(dir.length), parts = [];
    while (rest.trimStart().startsWith(",")) { const next = rest.trimStart().slice(1).trimStart(); if (next.startsWith(")")) { rest = next; break; } const l = literal(next); if (!l) { parts = []; break; } parts.push(l[0]); rest = l[1]; }
    if (parts.length && rest.trimStart().startsWith(")")) found.push("./" + parts.join("/"));
  }
  return found.map(unescape);
}
const files = execFileSync("git", ["-C", root, "ls-files", "-z"], { maxBuffer: 1 << 28 }).toString().split("\0").filter(f => /\.[cm]?[jt]sx?$/.test(f) && !f.includes("/🎫️tickets/") && !/\.d\.[cm]?ts$/.test(f));
let n = 0, miss = 0, extra = 0; const shown = [];
for (const file of files) {
  let source; try { if (statSync(root + "/" + file).size > 1.5e6) continue; source = readFileSync(root + "/" + file, "utf8"); } catch { continue; }
  n++;
  const want = m.commandUrlReferences(file, source).filter(x => !x.includes(":") && !x.startsWith("/")), got = urls(source);
  const a = want.filter(x => !got.includes(x)), b = got.filter(x => !want.includes(x));
  if (a.length) miss++; if (b.length) extra++;
  if (a.length) shown.push([file.slice(-80), "missing", a.slice(0, 3), "extra", b.slice(0, 3)]);
}
console.log({ files: n, filesWithMissing: miss, filesWithExtra: extra }); for (const s of shown) console.log(JSON.stringify(s));

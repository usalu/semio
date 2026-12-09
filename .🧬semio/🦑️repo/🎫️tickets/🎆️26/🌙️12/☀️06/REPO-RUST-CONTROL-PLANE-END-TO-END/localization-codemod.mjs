import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { codeMask, parseArgs, skipAt } from "./localization-lex.mjs";

const root = process.cwd();
const [rawMode, translationsFile, outFile, onlyPrefix] = process.argv.slice(2);
const dups = rawMode === "dups", mode = dups ? "apply" : rawMode;
const lawDir = readdirSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws")).find((n) => n.endsWith("language-catalogs"));
const lawPath = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws", lawDir);
const law = await import(join(lawPath, "🟦️.ts"));
const lawSource = readFileSync(join(lawPath, "🟦️.ts"), "utf8");
const [LIB, PROC] = [...lawSource.match(/const LAW_ROOTS = \[([^\]]*)\]/u)[1].matchAll(/"([^"]+)"/gu)].map((m) => m[1]);
const allowlistPath = join(lawPath, "🔒️allowlist/🔣️.json");
const allowlist = JSON.parse(readFileSync(allowlistPath, "utf8"));
const translations = translationsFile && translationsFile !== "-" && existsSync(translationsFile) ? JSON.parse(readFileSync(translationsFile, "utf8")) : {};
const ascii = (s) => s.replace(/[^A-Za-z0-9-]/gu, "");
const WS = "[ \\t\\n\\r\\f\\v\\u00a0]";
const LITERAL = "(\"(?:[^\"\\\\\\n]|\\\\.)*\"|'(?:[^'\\\\\\n]|\\\\.)*'|`(?:[^`\\\\]|\\\\.)*`)";
const SITES = [
  { kind: "error", re: new RegExp(`(new${WS}+|throw${WS}+)?\\bError\\(${WS}*${LITERAL}`, "gu") },
  { kind: "say", re: new RegExp(`\\bconsole\\.(log|error|warn|info|debug|table|group)\\(${WS}*${LITERAL}`, "gu") },
  { kind: "write", re: new RegExp(`\\b(stdout|stderr)\\.write\\(${WS}*${LITERAL}`, "gu") },
];
const isComment = (line) => /^(?:\/\/|\/\*|\*)/u.test(line.trim());
const RESERVED = new Set("break case catch class const continue debugger default delete do else enum export extends false finally for function if import in instanceof new null return super switch this throw true try typeof var void while with yield let static await async".split(" "));

const existingIds = new Set();
const walk = (dir, visit) => { for (const e of readdirSync(dir, { withFileTypes: true })) { if (e.isSymbolicLink() || ["node_modules", "target", ".git", "🗑️generated"].includes(e.name)) continue; const p = join(dir, e.name); if (e.isDirectory()) walk(p, visit); else visit(p); } };
for (const base of [LIB, PROC]) walk(join(root, base), (p) => { if (!p.endsWith("/🔣️.json") || !/📖️texts\/🔣️\.json$|🏷️texts\/🔣️\.json$/u.test(p)) return; try { const id = JSON.parse(readFileSync(p, "utf8")).id; if (id) existingIds.add(id); } catch {} });

const pascal = (id) => id.split("-").map((w) => w[0].toUpperCase() + w.slice(1)).join("");
const owners = new Map();
const ownerAt = (dir, id, existing) => {
  if (owners.has(dir)) return owners.get(dir);
  const texts = join(dir, "📖️texts");
  const tsPath = join(texts, "🟦️.ts");
  let spec;
  if (existing || existsSync(tsPath)) {
    const src = readFileSync(join(root, tsPath), "utf8");
    spec = { dir, texts, tsPath, refuse: /export const (refuse\w+V1)/u.exec(src)?.[1], say: /export const (say\w+V1)/u.exec(src)?.[1], id: /bindCatalogV1\("([^"]+)"/u.exec(src)?.[1] };
  } else {
    let useId = id;
    if (existingIds.has(useId)) useId = `${dirname(dir).split("/").map(ascii).filter(Boolean).slice(-1)[0] ?? "x"}-${id}`;
    existingIds.add(useId);
    spec = { dir, texts, tsPath, refuse: `refuse${pascal(useId)}V1`, say: `say${pascal(useId)}V1`, id: useId, generate: true };
  }
  spec.jsonPath = join(texts, "🔣️.json");
  owners.set(dir, spec);
  return spec;
};
const ownerOf = (path) => {
  if (path.startsWith(PROC + "/")) {
    const segs = path.slice(PROC.length + 1).split("/");
    if (ascii(segs[0]) === "artifacts" && ascii(segs[1] ?? "") === "native-build") return ownerAt(`${PROC}/${segs[0]}/${segs[1]}`, "native-build", false);
    return ownerAt(PROC, "process", true);
  }
  const segs = path.slice(LIB.length + 1).split("/");
  const top = ascii(segs[0]);
  if (segs.length === 1 || top === "build" || top === "workspace-cleanup" || top === "agent-clients") return ownerAt(`${LIB}/${segs.length === 1 || top !== "build" ? readdirSync(join(root, LIB)).find((n) => ascii(n) === "build") : segs[0]}`, "build", true);
  if (top === "caching") return ownerAt(`${LIB}/${segs[0]}`, "caching", true);
  if (top === "dependencies") return ownerAt(`${LIB}/${segs[0]}`, "dependencies", true);
  if (top === "commands" && segs.length > 2) return ascii(segs[1]) === "verify" ? ownerAt(`${LIB}/${segs[0]}/${segs[1]}`, "verify", true) : ownerAt(`${LIB}/${segs[0]}/${segs[1]}`, ascii(segs[1]), false);
  return ownerAt(`${LIB}/${segs[0]}`, top, false);
};
const areaOf = (path, owner) => { const rest = path.slice(owner.dir.length + 1).split("/"); const a = rest.length > 1 ? ascii(rest[0]) : ""; return a || owner.id; };

const slug = (en) => en.replace(/\{\{|\}\}/gu, " ").replace(/\{[A-Za-z_]\w*\}/gu, " ").toLowerCase().replace(/[^a-z0-9]+/gu, " ").trim().split(" ").filter(Boolean).slice(0, 7).join("-").slice(0, 56).replace(/-$/u, "") || "message";
const catalogs = new Map();
const catalogOf = (owner) => {
  if (!catalogs.has(owner.dir)) {
    const json = existsSync(join(root, owner.jsonPath)) ? JSON.parse(readFileSync(join(root, owner.jsonPath), "utf8")) : { version: 1, id: owner.id, languages: ["en", "de"], messages: {} };
    const byEn = new Map();
    for (const [k, leaf] of Object.entries(json.messages)) if (!byEn.has(leaf.en)) byEn.set(leaf.en, k);
    catalogs.set(owner.dir, { json, byEn, added: {} });
  }
  return catalogs.get(owner.dir);
};
const keyFor = (owner, area, en, de) => {
  const cat = catalogOf(owner);
  if (cat.byEn.has(en) && cat.json.messages[cat.byEn.get(en)].de === de) return cat.byEn.get(en);
  let key = `${area}.${slug(en)}`;
  if (cat.json.messages[key] !== undefined && cat.json.messages[key].en !== en) key += "-" + createHash("sha1").update(en).digest("hex").slice(0, 6);
  if (cat.json.messages[key] === undefined) { cat.json.messages[key] = { en, de }; cat.byEn.set(en, key); cat.added[key] = true; }
  return key;
};

const cook = (raw, quote) => quote === "`" ? new Function("return `" + raw + "`")() : new Function("return " + quote + raw + quote)();
function nameOf(expr) {
  let e = expr.trim().replace(/^await\s+/u, "").replace(/[!?]+$/u, "");
  if (/^new Date\b/u.test(e)) return "time";
  const wrapped = /^String\(([\s\S]*)\)$/u.exec(e);
  if (wrapped && wholeCall(e, "String(")) return nameOf(wrapped[1]);
  if (/^JSON\.stringify\(/u.test(e)) return "detail";
  const len = /([A-Za-z_]\w*)\.length$/u.exec(e);
  if (len) return len[1] + "Count";
  for (;;) { const m = /(\([^()]*\)|\[[^\[\]]*\])$/u.exec(e); if (!m) break; e = e.slice(0, m.index).replace(/[!?.]+$/u, "").replace(/\.(?:join|toString|toFixed|toISOString|trim|slice|replace|padStart|padEnd|toLowerCase|toUpperCase|map|filter|sort|at|split|concat|toSorted|keys|values)$/u, ""); }
  const m = /([A-Za-z_][A-Za-z0-9_]*)$/u.exec(e);
  if (!m) return "value";
  return m[1] === "length" ? "count" : m[1];
}
const wholeCall = (e, prefix) => { if (!e.startsWith(prefix)) return false; const open = prefix.length - 1; const p = parseArgs(e, open); return p?.close === e.length - 1; };
const stringy = (e) => /^(?:"|')/u.test(e) && skipAt(e, 0, undefined) === e.length || /^-?\d+(?:\.\d+)?$/u.test(e) || wholeCall(e, "String(") || wholeCall(e, "JSON.stringify(") || /\.length$/u.test(e) || /\.(?:join|toString|toFixed|toISOString|trim)\([^()]*\)$/u.test(e) || /^`/u.test(e) && skipAt(e, 0, undefined) === e.length;

const BAD_TOP = new Set([..."?:|&=<>-*/%,"]);
const splitPlus = (text, start, end) => {
  const parts = []; let from = start, depth = 0, i = start, prev;
  while (i < end) {
    const e = skipAt(text, i, prev, text.slice(Math.max(0, i - 12), i));
    if (e >= 0) { i = e; prev = "x"; continue; }
    const c = text[i];
    if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") depth--;
    else if (depth === 0) {
      if (c === "+") { if (text[i + 1] === "+" || text[i - 1] === "+") return undefined; parts.push(text.slice(from, i)); from = i + 1; }
      else if (c === "?" && text[i + 1] === ".") {}
      else if (c === "!" && text[i + 1] !== "=") {}
      else if (BAD_TOP.has(c) || c === "!" || c === ";") return undefined;
    }
    if (!/\s/u.test(c)) prev = c;
    i++;
  }
  parts.push(text.slice(from, end));
  return parts;
};
const analyze = (text, start, end, stripNewline) => {
  const parts = splitPlus(text, start, end);
  if (!parts) return { reason: "operators" };
  const names = new Map(), used = new Set(), values = [];
  let en = "", first = true;
  const placeholder = (expr) => {
    const e = expr.trim();
    if (!names.has(e)) { let n = nameOf(e), k = n, c = 2; while (used.has(k)) k = n + c++; used.add(k); names.set(e, k); values.push([k, e]); }
    return `{${names.get(e)}}`;
  };
  for (const part of parts) {
    const t = part.trim();
    const lit = t === "" ? -1 : skipAt(t, 0, undefined);
    if (lit === t.length && (t[0] === '"' || t[0] === "'")) { en += cook(t.slice(1, -1), t[0]).replace(/[{}]/gu, (c) => c + c); }
    else if (lit === t.length && t[0] === "`") {
      let j = 1;
      while (j < t.length - 1) {
        const k = t.indexOf("${", j);
        let stop = k < 0 || k >= t.length - 1 ? t.length - 1 : k;
        for (let s = j; s < stop; s++) if (t[s] === "\\") { s++; }
        const seg = t.slice(j, stop);
        if (seg !== "") en += cook(seg, "`").replace(/[{}]/gu, (c) => c + c);
        if (stop === t.length - 1) break;
        const q = parseArgs("(" + t.slice(stop + 2) + ")", 0);
        let depth = 1, p = stop + 2, prev;
        while (p < t.length) { const e2 = skipAt(t, p, prev, t.slice(Math.max(0, p - 12), p)); if (e2 >= 0) { p = e2; prev = "x"; continue; } if (t[p] === "{") depth++; else if (t[p] === "}" && --depth === 0) break; if (!/\s/u.test(t[p])) prev = t[p]; p++; }
        en += placeholder(t.slice(stop + 2, p));
        j = p + 1;
      }
    } else { if (first) return { reason: "first-not-literal" }; if (t === "") return { reason: "empty" }; en += placeholder(t); }
    first = false;
  }
  if (stripNewline) en = en.replace(/\\n$/u, "").replace(/\n$/u, "");
  return { en, values };
};
const valueCode = (values) => values.length === 0 ? "" : "{" + values.map(([k, e]) => { const v = stringy(e) ? e : `String(${e})`; return v === k ? k : `${k}:${v}`; }).join(",") + "}";
const codeOf = (en) => /required|must|expected|invalid|unknown|unsupported|exceed|duplicate|differ|mismatch|disagree|only|cannot|overlap|outside|not /iu.test(en) ? "invalid" : "failed";

const sources = law.readLanguageLawSourcesV1(root).filter((s) => /\.(?:ts|mts|mjs|cjs)$/u.test(s.path) && !s.path.includes("⚖️laws/🗣️language-catalogs/"));
const manual = [], unique = new Set(), changed = [], missing = new Set();
const importFor = (file, owner, names, text) => {
  const target = join(root, owner.tsPath);
  let rel = relative(dirname(join(root, file)), target).split("\\").join("/");
  if (!rel.startsWith(".")) rel = "./" + rel;
  const re = /^import\s+(?!type\b)\{([^}]*)\}\s+from\s+["']([^"']+)["'](?:\s+with\s*\{[^}]*\})?;?[ \t]*$/gmu;
  for (const m of text.matchAll(re)) {
    if (join(dirname(join(root, file)), m[2]) !== target) continue;
    const have = m[1].split(",").map((s) => s.trim()).filter(Boolean);
    const add = names.filter((n) => !have.includes(n));
    if (add.length === 0) return text;
    const next = m[0].replace(/\{[^}]*\}/u, `{ ${[...have, ...add].join(", ")} }`);
    return text.slice(0, m.index) + next + text.slice(m.index + m[0].length);
  }
  const all = [...text.matchAll(/^import\b[\s\S]*?\bfrom\s+["'][^"']+["'](?:\s+with\s*\{[^}]*\})?;?[ \t]*$/gmu)];
  const line = `import { ${names.join(", ")} } from "${rel}";`;
  if (all.length === 0) return line + "\n" + text;
  const last = all.at(-1), at = last.index + last[0].length;
  return text.slice(0, at) + "\n" + line + text.slice(at);
};

for (const source of sources) {
  if (onlyPrefix && !new RegExp(onlyPrefix, "u").test(source.path.replace(/[^A-Za-z0-9\-\/]/gu, ""))) continue;
  const allowed = allowlist.files[source.path] ?? 0;
  const actualNow = law.proseSitesV1(source.text);
  if (!dups && actualNow <= allowed) continue;
  if (dups && actualNow === 0) continue;
  const owner = ownerOf(source.path);
  if (!owner) { manual.push({ path: source.path, reason: "owner-manual" }); continue; }
  if (/\.cjs$/u.test(source.path)) { manual.push({ path: source.path, reason: "cjs" }); continue; }
  let text = readFileSync(join(root, source.path), "utf8");
  if (text !== source.text) { manual.push({ path: source.path, reason: "changed-since-read" }); continue; }
  const mask = codeMask(text);
  const cands = [];
  let offset = 0;
  text.split("\n").forEach((line, ln) => {
    if (!isComment(line)) for (const { kind, re } of SITES) for (const m of line.matchAll(re)) {
      const lit = kind === "error" ? m[2] : m[2];
      if (lit.startsWith("`") && lit.includes("\n")) continue;
      if (!law.isProseV1(lit.slice(1, -1).replace(/\$\{[^}]*\}/gu, "XX"))) continue;
      cands.push({ kind, m, idx: offset + m.index, ln: ln + 1, lineText: line });
    }
    offset += line.length + 1;
  });
  const need = actualNow - allowed;
  let chosen = allowed === 0 ? cands : cands.slice(-need);
  if (dups) {
    const known = new Set();
    for (const m of text.matchAll(new RegExp(`${owner.refuse}\\(\\s*"[a-z]+"\\s*,\\s*"([^"]+)"`, "gu"))) { const leaf = catalogOf(owner).json.messages[m[1]]; if (leaf) known.add(leaf.en); }
    chosen = cands.filter((c) => { const callName = c.kind === "error" ? "Error(" : "x"; if (c.kind !== "error") return false; const open = c.idx + c.m[0].indexOf(callName) + callName.length - 1; const parsed = parseArgs(text, open); if (!parsed) return false; const a = analyze(text, parsed.args[0][0], parsed.args[0][1], false); return !a.reason && known.has(translations[a.en]?.en ?? a.en); });
  }
  const edits = [];
  const wantRefuse = [], wantSay = [];
  for (const c of chosen.sort((a, b) => b.idx - a.idx)) {
    const where = `${source.path}:${c.ln}`;
    const callName = c.kind === "error" ? "Error(" : c.kind === "say" ? `console.${c.m[1]}(` : `${c.m[1]}.write(`;
    const callIdx = c.idx + c.m[0].indexOf(callName);
    if (!mask[callIdx]) { manual.push({ path: where, reason: "embedded-in-string-or-comment", text: c.lineText.trim().slice(0, 160) }); continue; }
    const open = callIdx + callName.length - 1;
    const parsed = parseArgs(text, open);
    if (!parsed) { manual.push({ path: where, reason: "unparsed" }); continue; }
    const { args, close } = parsed;
    let spanStart = callIdx;
    if (c.kind === "error") { if (c.m[1] && c.m[1].startsWith("new")) spanStart = c.idx; }
    else if (c.kind === "write" && text.slice(callIdx - 8, callIdx) === "process.") spanStart = callIdx - 8;
    if (c.kind !== "error" && args.length !== 1) { manual.push({ path: where, reason: "multi-arg", text: c.lineText.trim().slice(0, 160) }); continue; }
    if (args.length > 2) { manual.push({ path: where, reason: "many-args" }); continue; }
    const a = analyze(text, args[0][0], args[0][1], c.kind === "write");
    if (a.reason) { manual.push({ path: where, reason: a.reason, text: c.lineText.trim().slice(0, 200) }); continue; }
    if (c.kind !== "error" && !owner.say) { manual.push({ path: where, reason: "no-say-helper", text: c.lineText.trim().slice(0, 200) }); continue; }
    unique.add(a.en);
    const tr = translations[a.en];
    if (mode !== "apply") continue;
    if (!tr) { missing.add(a.en); continue; }
    const en = tr.en ?? a.en, de = tr.de;
    const key = keyFor(owner, areaOf(source.path, owner), en, de);
    const values = valueCode(a.values);
    let code;
    if (c.kind === "error") {
      const opts = args[1] ? text.slice(args[1][0], args[1][1]).trim() : undefined;
      code = `${owner.refuse}("${codeOf(en)}","${key}"${values || opts ? "," + (values || "{}") : ""}${opts ? "," + opts : ""})`;
      wantRefuse.push(1);
    } else {
      const level = c.kind === "write" ? (c.m[1] === "stderr" ? "info" : "info") : c.m[1] === "error" ? "error" : c.m[1] === "warn" ? "warn" : "info";
      code = `${owner.say}("${key}"${values || level !== "info" ? "," + (values || "{}") : ""}${level !== "info" ? `,"${level}"` : ""})`;
      wantSay.push(1);
    }
    edits.push([spanStart, close + 1, code]);
  }
  if (mode !== "apply" || edits.length === 0) continue;
  for (const [s, e, code] of edits) text = text.slice(0, s) + code + text.slice(e);
  const names = [...(wantRefuse.length ? [owner.refuse] : []), ...(wantSay.length ? [owner.say] : [])];
  const after = readFileSync(join(root, source.path), "utf8");
  if (after !== source.text) { manual.push({ path: source.path, reason: "changed-during-edit" }); continue; }
  writeFileSync(join(root, source.path), importFor(source.path, owner, names, text));
  changed.push({ path: source.path, n: edits.length });
}
if (mode === "apply") {
  for (const [dir, cat] of catalogs) {
    const owner = owners.get(dir);
    if (Object.keys(cat.added).length === 0 && existsSync(join(root, owner.jsonPath))) continue;
    mkdirSync(join(root, owner.texts), { recursive: true });
    const fresh = existsSync(join(root, owner.jsonPath)) ? JSON.parse(readFileSync(join(root, owner.jsonPath), "utf8")) : cat.json;
    for (const k of Object.keys(cat.added)) fresh.messages[k] = cat.json.messages[k];
    writeFileSync(join(root, owner.jsonPath), JSON.stringify(fresh, null, 2) + "\n");
    if (owner.generate && !existsSync(join(root, owner.tsPath))) writeTexts(owner);
  }
}
function writeTexts(owner) {
  const cache = [...owners.values()].find((o) => !o.generate);
  const lang = (f) => join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language", f);
  const rel = (p) => { let r = relative(join(root, owner.texts), p).split("\\").join("/"); return r.startsWith(".") ? r : "./" + r; };
  const P = pascal(owner.id), C = owner.id.toUpperCase().replace(/-/gu, "_");
  const body = `import { bindCatalogV1, type TextValuesV1 } from "${rel(lang("📖️catalog/🟦️.ts"))}";
import { repoErrorV1, type RepoErrorCodeV1, type RepoErrorV1 } from "${rel(lang("🚨️error/🟦️.ts"))}";
import { sayV1, type ProgressLevelV1 } from "${rel(lang("📣️progress/🟦️.ts"))}";
import catalog from "./🔣️.json" with { type: "json" };

/** 📖️ The texts of ${owner.id}: its refusals and progress lines in English and German. */
export const ${C}_TEXTS_V1 = bindCatalogV1("${owner.id}", catalog);

/** 🔑️ Every message key of this catalog. */
export type ${P}TextKeyV1 = keyof typeof catalog.messages;

/** 🚨️ Builds a refusal of this catalog as data; the CLI boundary renders it in the resolved language. */
export const ${owner.refuse} = (code: RepoErrorCodeV1, key: ${P}TextKeyV1, values: TextValuesV1 = {}, options?: ErrorOptions): RepoErrorV1 => repoErrorV1(${C}_TEXTS_V1, code, key, values, options);

/** 📢️ Says one line of this catalog as data; the CLI boundary renders it in the resolved language. */
export const ${owner.say} = (key: ${P}TextKeyV1, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): void => sayV1(${C}_TEXTS_V1, key, values, level);
`;
  writeFileSync(join(root, owner.tsPath), body);
}
if (outFile) writeFileSync(outFile, JSON.stringify({ unique: [...unique], manual, changed, missing: [...missing] }, null, 1));
console.log(JSON.stringify({ mode, unique: unique.size, manual: manual.length, changed: changed.length, missing: missing.size }));

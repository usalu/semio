import { readdirSync, readFileSync, existsSync, statSync } from "node:fs";
import { join, dirname, resolve, relative } from "node:path";
import { createRequire } from "node:module";

const root = "/Users/ueli/Documents/semio";
const ts: typeof import("typescript") = createRequire(join(root, "package.json"))("typescript");
const skip = new Set(["node_modules", ".cache", "dist", "🗑️generated", "🗑generated", ".git"]);
const exts = /\.(ts|tsx|mts|mjs)$/;
const files: string[] = [];
const walk = (d: string) => {
  for (const e of readdirSync(d, { withFileTypes: true })) {
    if (skip.has(e.name)) continue;
    const p = join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (exts.test(e.name)) files.push(p);
  }
};
for (const top of process.argv.slice(2).length ? process.argv.slice(2) : ["🧰️framework", "✏️s"]) {
  const p = join(root, top);
  if (existsSync(p)) walk(p);
}

type Info = { values: Set<string>; types: Set<string>; stars: { spec: string }[]; opaque: boolean; file: string };
const infoCache = new Map<string, Info | null>();
const sfCache = new Map<string, import("typescript").SourceFile>();
const parse = (f: string) => {
  let sf = sfCache.get(f);
  if (!sf) {
    const k = f.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
    sf = ts.createSourceFile(f, readFileSync(f, "utf8"), ts.ScriptTarget.Latest, true, k);
    sfCache.set(f, sf);
  }
  return sf;
};
const tryFile = (p: string) => {
  try { return statSync(p).isFile() ? p : null; } catch { return null; }
};
const resolveSpec = (from: string, spec: string): string | null => {
  const base = resolve(dirname(from), spec);
  const alt = base.replace(/\.m?js$/, (m) => (m === ".mjs" ? ".mts" : ".ts"));
  const cands = [base, alt, alt + "x", base + ".ts", base + ".tsx", base + ".mts", base + ".mjs", base + ".js"];
  for (const idx of ["🟦️.ts", "index.ts", "index.tsx", "index.mts", "index.mjs"]) cands.push(join(base, idx));
  for (const c of cands) {
    const r = tryFile(c);
    if (r) return r;
  }
  return null;
};
const hasMod = (n: import("typescript").Node, k: import("typescript").SyntaxKind) =>
  ts.canHaveModifiers(n) && !!ts.getModifiers(n)?.some((m) => m.kind === k);

const info = (f: string): Info | null => {
  if (infoCache.has(f)) return infoCache.get(f)!;
  if (!/\.(ts|tsx|mts|mjs|js)$/.test(f)) { infoCache.set(f, null); return null; }
  const r: Info = { values: new Set(), types: new Set(), stars: [], opaque: false, file: f };
  infoCache.set(f, r);
  const sf = parse(f);
  const K = ts.SyntaxKind;
  const names = (b: import("typescript").BindingName, out: string[]) => {
    if (ts.isIdentifier(b)) out.push(b.text);
    else for (const e of b.elements) if (!ts.isOmittedExpression(e)) names(e.name, out);
  };
  const addNs = (s: import("typescript").Statement) => {
    if (ts.isModuleDeclaration(s) && ts.isIdentifier(s.name)) r.values.add(s.name.text);
  };
  for (const s of sf.statements) {
    if (ts.isExportDeclaration(s)) {
      const typeOnly = s.isTypeOnly;
      const spec = s.moduleSpecifier && ts.isStringLiteral(s.moduleSpecifier) ? s.moduleSpecifier.text : null;
      if (!s.exportClause) {
        if (spec) r.stars.push({ spec });
      } else if (ts.isNamespaceExport(s.exportClause)) {
        (typeOnly ? r.types : r.values).add(s.exportClause.name.text);
      } else {
        for (const e of s.exportClause.elements) (typeOnly || e.isTypeOnly ? r.types : r.values).add(e.name.text);
      }
      continue;
    }
    if (ts.isExportAssignment(s)) {
      r.values.add(s.isExportEquals ? "export=" : "default");
      if (s.isExportEquals) r.opaque = true;
      continue;
    }
    if (ts.isImportEqualsDeclaration(s) && hasMod(s, K.ExportKeyword)) { r.values.add(s.name.text); continue; }
    if (!hasMod(s, K.ExportKeyword)) continue;
    if (hasMod(s, K.DefaultKeyword)) r.values.add("default");
    if (ts.isFunctionDeclaration(s) || ts.isClassDeclaration(s) || ts.isEnumDeclaration(s)) {
      if (s.name && !hasMod(s, K.DefaultKeyword)) r.values.add(s.name.text);
    } else if (ts.isVariableStatement(s)) {
      const out: string[] = [];
      for (const d of s.declarationList.declarations) names(d.name, out);
      out.forEach((n) => r.values.add(n));
    } else if (ts.isInterfaceDeclaration(s) || ts.isTypeAliasDeclaration(s)) r.types.add(s.name.text);
    else addNs(s);
  }
  return r;
};

const lookup = (f: string, name: string, seen = new Set<string>()): "value" | "type" | null => {
  if (seen.has(f + "\0" + name)) return null;
  seen.add(f + "\0" + name);
  const i = info(f);
  if (!i) return "value";
  if (i.opaque) return "value";
  if (i.values.has(name)) return "value";
  if (i.types.has(name)) return "type";
  let best: "value" | "type" | null = null;
  if (name !== "default") {
    for (const s of reexportStars(f)) {
      if (!s.startsWith(".")) { best = "value"; continue; }
      const t = resolveSpec(f, s);
      if (!t) continue;
      const r = lookup(t, name, seen);
      if (r === "value") return "value";
      if (r) best = r;
    }
  }
  return best;
};
const reexportStars = (f: string) => info(f)!.stars.map((s) => s.spec);

const reexportNamed = (f: string, name: string, seen = new Set<string>()): "value" | "type" | null => {
  return lookup(f, name, seen);
};

type Hit = { loc: string; symbol: string; target: string; spec: string; kind: "value" | "type"; via: string };
const hits: Hit[] = [];
const unresolved: string[] = [];
const rel = (p: string) => relative(root, p);

const resolveReexport = (from: string, spec: string, name: string) => {
  const t = resolveSpec(from, spec);
  return t;
};

for (const f of files) {
  const sf = parse(f);
  for (const s of sf.statements) {
    let spec: string | null = null;
    let items: { name: string; type: boolean; node: import("typescript").Node }[] = [];
    let declType = false;
    if (ts.isImportDeclaration(s) && ts.isStringLiteral(s.moduleSpecifier) && s.importClause) {
      spec = s.moduleSpecifier.text;
      declType = s.importClause.isTypeOnly;
      const nb = s.importClause.namedBindings;
      if (nb && ts.isNamedImports(nb))
        items = nb.elements.map((e) => ({ name: (e.propertyName ?? e.name).text, type: declType || e.isTypeOnly, node: e }));
      if (s.importClause.name) items.push({ name: "default", type: declType, node: s.importClause.name });
    } else if (ts.isExportDeclaration(s) && s.moduleSpecifier && ts.isStringLiteral(s.moduleSpecifier)) {
      spec = s.moduleSpecifier.text;
      declType = s.isTypeOnly;
      if (s.exportClause && ts.isNamedExports(s.exportClause))
        items = s.exportClause.elements.map((e) => ({ name: (e.propertyName ?? e.name).text, type: declType || e.isTypeOnly, node: e }));
    }
    if (!spec || !spec.startsWith(".") || !items.length) continue;
    const target = resolveSpec(f, spec);
    if (!target) { unresolved.push(`${rel(f)}:${sf.getLineAndCharacterOfPosition(s.getStart()).line + 1} ${spec}`); continue; }
    if (!/\.(ts|tsx|mts|mjs)$/.test(target)) continue;
    for (const it of items) {
      if (lookup(target, it.name)) continue;
      const line = sf.getLineAndCharacterOfPosition(it.node.getStart()).line + 1;
      hits.push({ loc: `${rel(f)}:${line}`, symbol: it.name, target: rel(target), spec, kind: it.type ? "type" : "value", via: "" });
    }
  }
}

const out = (h: Hit) => `${h.loc}\t${h.symbol}\t${h.target}`;
const v = hits.filter((h) => h.kind === "value");
const t = hits.filter((h) => h.kind === "type");
console.log(`scanned ${files.length} files`);
console.log(`BROKEN VALUE IMPORTS: ${v.length}`);
v.forEach((h) => console.log(out(h)));
console.log(`BROKEN TYPE-ONLY IMPORTS: ${t.length}`);
t.forEach((h) => console.log(out(h)));
console.log(`UNRESOLVED RELATIVE SPECIFIERS: ${unresolved.length}`);
unresolved.forEach((u) => console.log(u));

if (process.env.TRIAGE) {
  const lostRoot = join(root, ".cache/f/lost");
  const dirs = readdirSync(lostRoot).filter((d) => /^\d+-/.test(d)).sort((a, b) => {
    const [ta, na] = a.split("-"), [tb, nb] = b.split("-");
    return Number(tb) - Number(ta) || Number(nb) - Number(na);
  });
  const seenPair = new Set<string>();
  const defIndex = new Map<string, string[]>();
  for (const f of files) {
    const i = info(f);
    if (!i) continue;
    for (const n of i.values) (defIndex.get(n) ?? defIndex.set(n, []).get(n)!).push(rel(f));
  }
  console.log("TRIAGE");
  for (const h of v) {
    const k = h.target + "\t" + h.symbol;
    if (seenPair.has(k)) continue;
    seenPair.add(k);
    const copies: string[] = [];
    for (const d of dirs) {
      const c = join(lostRoot, d, h.target);
      if (!existsSync(c)) continue;
      infoCache.delete(c); sfCache.delete(c);
      const i = info(c);
      if (i && (i.values.has(h.symbol))) copies.push(d);
    }
    const elsewhere = (defIndex.get(h.symbol) ?? []).filter((f) => f !== h.target).slice(0, 3);
    console.log(`${h.symbol}\t${h.target}\n   lost=${copies.length ? copies.slice(0, 2).join(",") : "NONE"}\n   elsewhere=${elsewhere.join(" | ") || "NONE"}`);
  }
}

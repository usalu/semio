// Read-only audit: relative named imports whose target module does not export them.
// Run with the repo's bun. Writes missing-exports-2026-12-15.md next to this file.
import { existsSync, readFileSync, statSync } from "node:fs";
import { readdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "/Users/ueli/Documents/semio";
const HERE = path.dirname(fileURLToPath(import.meta.url));
const OUT = path.join(HERE, "missing-exports-2026-12-15.md");
const LOST = path.join(REPO, ".cache/f/lost");
const ROOTS = [
  path.join(REPO, "🧰️framework"),
  path.join(REPO, "✏️s/🔌️plugins/🏭️process"),
];

const IMPORT_RE =
  /\bimport\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*["']([^"']+)["']/g;
const EXPORT_DECL_RE =
  /\bexport\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:const\s+enum|function\*?|const|let|var|class|type|interface|enum|namespace)\s+([\w$]+)/g;
const EXPORT_DEFAULT_RE = /\bexport\s+default\b/g;
const EXPORT_LIST_RE = /\bexport\s+(?:type\s+)?\{([^}]*)\}/g;
const EXPORT_DESTRUCT_RE = /\bexport\s+(?:const|let|var)\s*\{([^}]*)\}/g;
const EXPORT_STAR_RE = /\bexport\s+\*\s*(?:as\s+([\w$]+)\s*)?from\s*["']([^"']+)["']/g;

const skipDir = (name: string) =>
  name === "node_modules" || name === ".cache" || (name.includes("🗑") && name.includes("generated"));

async function walk(dir: string, out: string[]): Promise<void> {
  let entries;
  try {
    entries = await readdir(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const e of entries) {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (!skipDir(e.name)) await walk(full, out);
    } else if (e.isFile() && e.name.endsWith(".ts")) {
      out.push(full);
    }
  }
}

function stripComments(src: string): string {
  const blank = (m: string) => m.replace(/[^\n]/g, " ");
  return src
    .replace(/\/\*[\s\S]*?\*\//g, blank)
    .replace(/(^|[\s;])\/\/[^\n]*/gm, blank);
}

function isFile(p: string): boolean {
  try {
    return statSync(p).isFile();
  } catch {
    return false;
  }
}

function resolveModule(fromFile: string, spec: string): string | null {
  const base = path.resolve(path.dirname(fromFile), spec);
  const stems = /\.m?js$/.test(base) ? [base.replace(/\.m?js$/, "")] : [];
  const cands = [
    ...stems.flatMap((s) => [s + ".ts", s + ".tsx", s + ".d.ts"]),
    base,
    base + ".ts",
    base + ".tsx",
    base + ".d.ts",
    path.join(base, "index.ts"),
    path.join(base, "index.tsx"),
  ];
  return cands.find(isFile) ?? null;
}

// import side: `a, b as c, type d` -> imported names a, b, d
// export side: `a, b as c, type d` -> exported names a, c, d
function listNames(list: string, kind: "import" | "export"): string[] {
  const out: string[] = [];
  for (const raw of list.split(",")) {
    const s = raw.trim().replace(/^type\s+/, "");
    if (!s) continue;
    const parts = s.split(/\s+as\s+/).map((x) => x.trim());
    out.push(kind === "import" ? parts[0] : parts[parts.length - 1]);
  }
  return out;
}

function destructNames(list: string): string[] {
  return list
    .split(",")
    .map((s) => s.trim().replace(/^\.\.\./, ""))
    .filter(Boolean)
    .map((s) => {
      let t = s;
      if (t.includes(":")) t = t.split(":")[1];
      t = t.split("=")[0];
      return t.trim();
    })
    .filter(Boolean);
}

const exportCache = new Map<string, Set<string>>();

function exportsOf(file: string, stack: Set<string> = new Set()): Set<string> {
  const hit = exportCache.get(file);
  if (hit) return hit;
  const names = new Set<string>();
  if (stack.has(file)) return names;
  stack.add(file);
  const src = stripComments(readFileSync(file, "utf8"));
  for (const m of src.matchAll(EXPORT_DECL_RE)) names.add(m[1]);
  for (const _ of src.matchAll(EXPORT_DEFAULT_RE)) names.add("default");
  for (const m of src.matchAll(EXPORT_LIST_RE)) for (const n of listNames(m[1], "export")) names.add(n);
  for (const m of src.matchAll(EXPORT_DESTRUCT_RE)) for (const n of destructNames(m[1])) names.add(n);
  for (const m of src.matchAll(EXPORT_STAR_RE)) {
    if (m[1]) {
      names.add(m[1]);
    } else {
      const t = resolveModule(file, m[2]);
      if (t) for (const n of exportsOf(t, stack)) if (n !== "default") names.add(n);
    }
  }
  stack.delete(file);
  exportCache.set(file, names);
  return names;
}

type Missing = {
  importer: string;
  mtime: number;
  line: number;
  spec: string;
  target: string;
  name: string;
};

const files: string[] = [];
for (const r of ROOTS) {
  if (!existsSync(r)) throw new Error(`missing root: ${r}`);
  await walk(r, files);
}

const missing: Missing[] = [];
const unresolved: { importer: string; line: number; spec: string }[] = [];

for (const f of files) {
  const src = stripComments(await readFile(f, "utf8"));
  const mtime = statSync(f).mtimeMs;
  for (const m of src.matchAll(IMPORT_RE)) {
    const spec = m[2];
    if (!spec.startsWith(".")) continue;
    const line = src.slice(0, m.index ?? 0).split("\n").length;
    const target = resolveModule(f, spec);
    if (!target) {
      unresolved.push({ importer: f, line, spec });
      continue;
    }
    const exp = exportsOf(target);
    for (const name of listNames(m[1], "import")) {
      if (!exp.has(name)) missing.push({ importer: f, mtime, line, spec, target, name });
    }
  }
}

missing.sort((a, b) => b.mtime - a.mtime || a.importer.localeCompare(b.importer) || a.line - b.line);

// Lost-cache copies: .cache/f/lost/<hash>/<repo-relative target path>
const lostDirs = existsSync(LOST)
  ? (await readdir(LOST, { withFileTypes: true }))
      .filter((e) => e.isDirectory())
      .map((e) => path.join(LOST, e.name))
  : [];

const lostCache = new Map<string, { path: string; mtime: number }[]>();
function lostCopies(target: string) {
  const rel = path.relative(REPO, target);
  let hits = lostCache.get(rel);
  if (!hits) {
    hits = [];
    for (const d of lostDirs) {
      const cand = path.join(d, rel);
      if (isFile(cand)) hits.push({ path: cand, mtime: statSync(cand).mtimeMs });
    }
    hits.sort((a, b) => b.mtime - a.mtime);
    lostCache.set(rel, hits);
  }
  return hits;
}

const rel = (p: string) => path.relative(REPO, p);
const out: string[] = [];
out.push(
  "# Missing imports (2026-12-15)",
  "",
  `Scanned ${files.length} .ts files under \`🧰️framework\` and \`✏️s/🔌️plugins/🏭️process\`.`,
  `Missing named imports: ${missing.length}. Relative imports with no resolvable target: ${unresolved.length}.`,
  "",
  "Sorted by the importing file's modification time, newest first. Lost copies are the newest file under `.cache/f/lost/*/<target path>` that exports the name.",
  "",
);

let i = 0;
for (const m of missing) {
  i++;
  const copies = lostCopies(m.target).filter((c) => exportsOf(c.path).has(m.name));
  const found = copies[0];
  out.push(
    `## ${i}. \`${rel(m.importer)}:${m.line}\``,
    `- importer mtime: ${new Date(m.mtime).toISOString()}`,
    `- \`import { ${m.name} } from "${m.spec}"\``,
    `- target: \`${rel(m.target)}\` (does not export \`${m.name}\`)`,
    `- newest lost copy exporting \`${m.name}\`: ${found ? `\`${found.path}\`` : "none found"}${copies.length > 1 ? ` (${copies.length} copies export it)` : ""}`,
    "",
  );
}

if (unresolved.length) {
  out.push("## Unresolved relative imports", "");
  for (const u of unresolved) out.push(`- \`${rel(u.importer)}:${u.line}\` from "${u.spec}"`);
  out.push("");
}

await writeFile(OUT, out.join("\n"));
console.log(`missing: ${missing.length}, unresolved: ${unresolved.length}, files: ${files.length}`);
for (const m of missing.slice(0, 15)) {
  console.log(`${rel(m.importer)}:${m.line} -> ${m.name} from ${rel(m.target)}`);
}
console.log(`report: ${OUT}`);

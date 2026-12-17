import { readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";

const SCHEMA_DIRECTORIES: ReadonlySet<string> = new Set(["🧬️schema", "📖️texts"]);
const UNRENDERED = "unrendered: ";
const unrenderedOf = (comment: unknown): ReadonlySet<string> => typeof comment === "string" && comment.startsWith(UNRENDERED) ? new Set(comment.slice(UNRENDERED.length).split(" (")[0]!.split(/\s*,\s*/u)) : new Set();


/** 🔤️ One closed set of values that a catalog renders: where it is declared, which key family of which catalog renders it, and the values without a text. */
export type EnumTextPairV1 = Readonly<{ enumFile: string; enumPath: string; catalog: string; family: string; missing: readonly string[] }>;

/** 🗣️ The enums of the schemas whose values a catalog renders under a key family `<family>.<value>`, found from the schemas alone: a family of at least four keys that overlaps an enum of the same neighbourhood (the folder that holds the catalog's module) by 60% of the family and 50% of the enum. A value that is deliberately never rendered is declared on its enum by a `$comment` that starts with `unrendered: ` and lists the values, then a reason in parentheses, so no list is kept outside the schemas.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts (`textV1`, which renders an unknown key as a neutral line and reports a finding) */
export function enumTextPairsV1(framework: string): readonly EnumTextPairV1[] {
  const skip = new Set(["node_modules", "target", "🎯️target", "🗑️generated", "🤖️generated", "📤️dist", "dist", ".cache"]);
  const catalogs: { file: string; messages: Record<string, unknown> }[] = [], enums: { file: string; path: string; values: ReadonlySet<string>; unrendered: ReadonlySet<string> }[] = [];
  const walk = (node: unknown, file: string, path: string): void => {
    if (Array.isArray(node)) { node.forEach((item, index) => walk(item, file, `${path}/${index}`)); return; }
    if (typeof node !== "object" || node === null) return;
    const row = node as Record<string, unknown>;
    if (Array.isArray(row.enum) && row.enum.length >= 3 && row.enum.every((value) => typeof value === "string")) enums.push({ file, path, values: new Set(row.enum as string[]), unrendered: unrenderedOf(row.$comment) });
    for (const [key, value] of Object.entries(row)) walk(value, file, `${path}/${key}`);
  };
  const visit = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.isSymbolicLink()) continue;
      const path = join(directory, entry.name);
      if (entry.isDirectory()) { if (!skip.has(entry.name)) visit(path); continue; }
      if (!entry.name.endsWith(".json") || !SCHEMA_DIRECTORIES.has(basename(directory))) continue;
      let document: unknown;
      try { document = JSON.parse(readFileSync(path, "utf8")); } catch { continue; }
      const file = relative(framework, path).split("\\").join("/"), row = document as { languages?: unknown; messages?: unknown };
      if (entry.name === "🔣️.json" && typeof document === "object" && document !== null && JSON.stringify(row.languages) === '["en","de"]' && typeof row.messages === "object" && row.messages !== null) catalogs.push({ file, messages: row.messages as Record<string, unknown> });
      walk(document, file, "");
    }
  };
  visit(framework);
  const out: EnumTextPairV1[] = [];
  for (const catalog of catalogs) {
    const module = dirname(dirname(dirname(catalog.file))), families = new Map<string, Set<string>>();
    for (const key of Object.keys(catalog.messages)) {
      const dot = key.lastIndexOf(".");
      if (dot > 0) { const family = key.slice(0, dot), set = families.get(family) ?? new Set<string>(); set.add(key.slice(dot + 1)); families.set(family, set); }
    }
    for (const [family, suffixes] of families) {
      if (suffixes.size < 4) continue;
      for (const candidate of enums) {
        if (!candidate.file.startsWith(module + "/")) continue;
        const shared = [...candidate.values].filter((value) => suffixes.has(value)).length;
        if (shared < 4 || shared / suffixes.size < 0.6 || shared / candidate.values.size < 0.5) continue;
        out.push({ enumFile: candidate.file, enumPath: candidate.path, catalog: catalog.file, family, missing: [...candidate.values].filter((value) => !suffixes.has(value) && !candidate.unrendered.has(value)).sort() });
      }
    }
  }
  return out.sort((a, b) => (a.catalog + a.family + a.enumFile + a.enumPath < b.catalog + b.family + b.enumFile + b.enumPath ? -1 : 1));
}

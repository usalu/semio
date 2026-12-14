import { readFileSync, writeFileSync } from "fs";

/** 🧬 Structural three-way merge of catalog JSON: bun merge3.ts <base> <ours> <theirs> <out>; objects merge per key, arrays of objects with unique ids merge per id, everything else is atomic; conflicts are printed and make the exit code 1. */
const [base, ours, theirs, out] = process.argv.slice(2).map((f, i) => (i < 3 ? JSON.parse(readFileSync(f, "utf8")) : f));
const eq = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const conflicts: string[] = [];
const keyed = (a: unknown): a is { id: string }[] =>
  Array.isArray(a) && a.length > 0 && a.every((x) => x && typeof x === "object" && typeof x.id === "string") && new Set(a.map((x) => x.id)).size === a.length;
const merge = (b: any, o: any, t: any, path: string): any => {
  if (eq(o, t)) return o;
  if (eq(b, o)) return t;
  if (eq(b, t)) return o;
  if (b && o && t && typeof b === "object" && typeof o === "object" && typeof t === "object" && !Array.isArray(b) && !Array.isArray(o) && !Array.isArray(t)) {
    const result: any = {};
    for (const k of [...Object.keys(o), ...Object.keys(t).filter((k) => !(k in o))]) {
      if (!(k in o) && k in b) { if (eq(b[k], t[k])) continue; conflicts.push(`${path}/${k}: removed by ours, changed by theirs`); continue; }
      if (!(k in t) && k in b) { if (eq(b[k], o[k])) continue; conflicts.push(`${path}/${k}: removed by theirs, changed by ours`); result[k] = o[k]; continue; }
      result[k] = merge(b[k], o[k], t[k], `${path}/${k}`);
    }
    return result;
  }
  if (keyed(b) && keyed(o) && keyed(t)) {
    const idx = (a: { id: string }[]) => new Map(a.map((x) => [x.id, x]));
    const [bi, oi, ti] = [idx(b), idx(o), idx(t)];
    const ids = [...oi.keys(), ...[...ti.keys()].filter((k) => !oi.has(k))];
    return ids.flatMap((id) => {
      if (!oi.has(id) && bi.has(id)) { if (!eq(bi.get(id), ti.get(id))) conflicts.push(`${path}[${id}]: removed by ours, changed by theirs`); return []; }
      if (!ti.has(id) && bi.has(id)) { if (!eq(bi.get(id), oi.get(id))) conflicts.push(`${path}[${id}]: removed by theirs, changed by ours`); return [oi.get(id)]; }
      return [merge(bi.get(id), oi.get(id), ti.get(id), `${path}[${id}]`)];
    });
  }
  conflicts.push(`${path}: both changed`);
  return o;
};
const merged = merge(base, ours, theirs, "");
writeFileSync(out as string, JSON.stringify(merged, null, 2) + "\n");
console.log(conflicts.length ? conflicts.join("\n") : "merged without conflicts");
process.exit(conflicts.length ? 1 : 0);

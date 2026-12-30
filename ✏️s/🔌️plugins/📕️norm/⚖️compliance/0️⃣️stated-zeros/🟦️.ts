/** 0️⃣ Stated zeros, TypeScript twin of `./🦀️.rs`: which entries of 0 are meant, which statements contradict the document, and what an edit does to them. */

export type StatedZero = { path: string; reason: string };
/** 🧭️ An entry where 0 can be true; `member` names the field that holds the 0 when the entry is a list, `used` whether the document reads it. */
export type ZeroPath = { template: string; member: string | null; used: boolean };
export type ZeroBasis = { basis: "open" | "reasonMissing" } | { basis: "stated"; reason: string };
export type StatementFault = "notAccepted" | "repeated" | "missing" | "notZero";
/** 🔺️ The rows an edit states or states anew, and the paths it withdraws. */
export type StatedZerosRows = { stated: StatedZero[]; withdrawn: string[] };

const pathPattern = /^[^.[\]]+(?:\.[^.[\]]+|\[id=[^\].=]+\])*$/;

function template(path: string): string | null {
  return pathPattern.test(path) ? path.replace(/\[id=[^\]]+\]/g, "[]") : null;
}

function own(value: unknown, key: string): unknown {
  return typeof value === "object" && value !== null && !Array.isArray(value) && Object.hasOwn(value, key) ? (value as Record<string, unknown>)[key] : undefined;
}

function entry(root: unknown, path: string): unknown {
  return [...path.matchAll(/\[id=([^\]]+)\]|([^.[\]]+)/g)].reduce<unknown>((value, [, id, name]) => {
    if (name !== undefined) return own(value, name);
    if (!Array.isArray(value)) return own(value, id!);
    const rows = value.filter((row) => own(row, "id") === id);
    return rows.length === 1 ? rows[0] : undefined;
  }, root);
}

function same(a: unknown, b: unknown): boolean {
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return a === b;
  const [left, right] = [Object.entries(a), Object.entries(b)];
  return Array.isArray(a) === Array.isArray(b) && left.length === right.length && left.every(([key, value]) => Object.hasOwn(b, key) && same(value, (b as Record<string, unknown>)[key]));
}

function isZero(value: unknown, member: string | null): boolean {
  return member === null ? value === 0 : Array.isArray(value) && value.some((row) => own(row, member) === 0);
}

/** 🔤️ Orders paths by code point, as the Rust and Python twins do. */
function byPath(a: StatedZero, b: StatedZero): number {
  const [left, right] = [[...a.path], [...b.path]];
  const at = left.findIndex((char, index) => char !== right[index]);
  return at < 0 ? left.length - right.length : at >= right.length ? 1 : left[at]!.codePointAt(0)! - right[at]!.codePointAt(0)!;
}

/** 🎯️ The entry a statement has to name for the 0 at `path`: the entry itself, or the list when the 0 sits in one of its rows. */
export function covering(paths: readonly ZeroPath[], path: string): string | null {
  for (const rule of paths) {
    const row = rule.member === null ? null : /^(.*)\[\d+\]\.([^.[\]]+)$/.exec(path);
    const named = rule.member === null ? path : row?.[2] === rule.member ? row[1]! : null;
    if (rule.used && named !== null && template(named) === rule.template) return named;
  }
  return null;
}

/** 🚫️ The statements that contradict the document, by position. */
export function statementFaults(statements: readonly StatedZero[], paths: readonly ZeroPath[], root: unknown): [number, StatementFault][] {
  return statements.flatMap(({ path }, index): [number, StatementFault][] => {
    const rule = paths.find((rule) => rule.template === template(path));
    if (rule === undefined) return [[index, "notAccepted"]];
    if (statements.findIndex((other) => other.path === path) < index) return [[index, "repeated"]];
    if (!rule.used) return [];
    const value = entry(root, path);
    return value === undefined ? [[index, "missing"]] : isZero(value, rule.member) ? [] : [[index, "notZero"]];
  });
}

/** ⚖️ What the 0 at `path` rests on. */
export function zeroBasis(statements: readonly StatedZero[], paths: readonly ZeroPath[], path: string, root: unknown): ZeroBasis {
  const named = covering(paths, path);
  const held = statements.filter((statement) => statement.path === named);
  if (held.length !== 1 || statementFaults(held, paths, root).length > 0) return { basis: "open" };
  const reason = held[0]!.reason.trim();
  return reason === "" ? { basis: "reasonMissing" } : { basis: "stated", reason };
}

/** 🔗️ The statements that survive an edit: those whose own entry still has the same value. */
export function followed(statements: readonly StatedZero[], before: unknown, after: unknown): StatedZero[] {
  return statements.filter(({ path }) => same(entry(before, path), entry(after, path)));
}

/** ↪️ The statements an edit of several steps must make again, at the old path or under the renamed row. */
export function restated(statements: readonly StatedZero[], held: readonly StatedZero[], before: unknown, after: unknown, renamed: readonly [string, string] | null): StatedZero[] {
  return statements.flatMap((statement) => {
    const path = renamed !== null && statement.path.startsWith(renamed[0]) ? renamed[1] + statement.path.slice(renamed[0].length) : statement.path;
    const value = entry(before, statement.path);
    return value !== undefined && same(value, entry(after, path)) && !held.some((kept) => kept.path === path) ? [{ path, reason: statement.reason }] : [];
  });
}

export function applied(rows: StatedZerosRows, base: readonly StatedZero[]): StatedZero[] {
  const touched = new Set([...rows.withdrawn, ...rows.stated.map(({ path }) => path)]);
  return [...base.filter(({ path }) => !touched.has(path)), ...rows.stated].sort(byPath);
}

export function absorbed(rows: StatedZerosRows, later: StatedZerosRows): StatedZerosRows {
  const touched = new Set([...later.withdrawn, ...later.stated.map(({ path }) => path)]);
  return { stated: [...rows.stated.filter(({ path }) => !touched.has(path)), ...later.stated], withdrawn: [...rows.withdrawn.filter((path) => !touched.has(path)), ...later.withdrawn] };
}

export function inverse(rows: StatedZerosRows, base: readonly StatedZero[]): StatedZerosRows {
  const paths = [...rows.withdrawn, ...rows.stated.map(({ path }) => path)];
  return { stated: base.filter(({ path }) => paths.includes(path)), withdrawn: paths.filter((path) => !base.some((statement) => statement.path === path)) };
}

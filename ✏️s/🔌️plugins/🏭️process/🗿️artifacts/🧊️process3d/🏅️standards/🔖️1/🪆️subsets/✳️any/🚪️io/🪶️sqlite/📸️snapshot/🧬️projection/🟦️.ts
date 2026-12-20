import type { SqliteRow } from "@semio-tech/framework/io/sqlite-snapshot";
import type { Ieee754Cell } from "@semio-tech/framework/io/sqlite-snapshot/ieee754";
import { parseBinary64, type Binary64 } from "@semio-tech/framework/value/ieee754";
import schema from "./🔣️.json" with { type: "json" };

type FieldKind = "float" | "text" | "boolean";
type Field = Readonly<{ kind: FieldKind; path: string; optional?: boolean }>;
type Variant = Readonly<{ table: string; fields: readonly Field[]; pose?: boolean; solid?: "tool" | "component"; route?: string }>;
type Node = Record<string | number, unknown>;
type CompiledField = Readonly<{ kind: FieldKind; path: readonly (string | number)[]; optional?: boolean }>;
type CompiledVariant = Omit<Variant, "fields"> & Readonly<{ fields: readonly CompiledField[] }>;

function compile(variants: Readonly<Record<string, Variant>>): ReadonlyMap<string, CompiledVariant> {
  return new Map(Object.entries(variants).map(([name, variant]) => [name, {
    ...variant,
    fields: variant.fields.map(field => ({ ...field, path: field.path.split(".").map(key => /^\d+$/u.test(key) ? Number(key) : key) })),
  }]));
}

const recipes = compile(schema.recipes as Readonly<Record<string, Variant>>);
const measures = compile(schema.measures as Readonly<Record<string, Variant>>);

/** 🧭️ Resolves only a declared measure or recipe table and its fields. */
export function processSqliteVariant(kind: "recipe" | "measure", name: string): CompiledVariant {
  const variant = (kind === "recipe" ? recipes : measures).get(name);
  if (!variant) throw Error(`Unknown Process3d ${kind} ${name}`);
  return variant;
}

function fieldValue(record: unknown, path: CompiledField["path"]): unknown {
  let value = record;
  for (const key of path) {
    if (value === null || typeof value !== "object" || !Object.hasOwn(value, key)) return undefined;
    value = (value as Node)[key];
  }
  return value;
}

function writeField(record: Node, path: CompiledField["path"], value: unknown): void {
  let target = record;
  for (let index = 0; index < path.length - 1; index++) {
    const key = path[index]!;
    target[key] ??= typeof path[index + 1] === "number" ? [] : Object.create(null);
    target = target[key] as Node;
  }
  target[path.at(-1)!] = value;
}

/** 📤️ Projects authored fields in their SQLite column order, before scalar sidecars. */
export function projectProcessSqliteFields(variant: CompiledVariant, record: unknown): readonly Ieee754Cell[] {
  return variant.fields.map(field => {
    const value = fieldValue(record, field.path);
    if (value === undefined && field.optional) return null;
    if (field.kind === "float") return parseBinary64(value);
    if (field.kind === "text" && typeof value === "string") return value;
    if (field.kind === "boolean" && typeof value === "boolean") return value ? 1n : 0n;
    throw Error(`Invalid Process3d field ${field.path.join(".")}`);
  });
}

/** 📥️ Reconstructs nested arrays and objects from authored positions without coercing values. */
export function readProcessSqliteFields(variant: CompiledVariant, row: SqliteRow, readFloat: (index: number) => Binary64): Record<string, unknown> {
  const record: Node = Object.create(null);
  for (const [offset, field] of variant.fields.entries()) {
    const index = offset + 2;
    const raw = row.values[index];
    if (raw === null && field.optional) continue;
    if (field.kind === "float") writeField(record, field.path, readFloat(index));
    else if (field.kind === "text" && typeof raw === "string") writeField(record, field.path, raw);
    else if (field.kind === "boolean" && (raw === 1n || raw === 0n)) writeField(record, field.path, raw === 1n);
    else throw Error(`Invalid Process3d column ${field.path.join(".")}`);
  }
  return record;
}

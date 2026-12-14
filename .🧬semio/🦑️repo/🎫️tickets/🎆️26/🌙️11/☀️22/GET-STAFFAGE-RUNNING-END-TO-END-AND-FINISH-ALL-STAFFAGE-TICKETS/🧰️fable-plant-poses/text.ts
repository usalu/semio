/** 🖋️ An asset document read and written in its own serialisation (its indent and which arrays stand on one line), so that a rewritten document differs from the file only where its values differ.
 * @see ./bodies.ts */
import { readFileSync } from "node:fs";

export type Json = any;
/** 🧾 How a catalog file is written: its indent (none: one line) and which arrays stand on one line. */
export type Style = { readonly indent: number | undefined; readonly inline: "none" | "mesh" | "numeric" };

/** 📖 A document with the serialisation it was read in. */
export function read(file: string): { doc: Json; style: Style; text: string } {
  const text = readFileSync(file, "utf8");
  const indent = text.startsWith("{\n") ? text.indexOf('"') - 2 : undefined;
  const inline = /"(translation|at)": \[-?\d/.test(text) ? "numeric" : /"vertices": \[\[/.test(text) ? "mesh" : "none";
  return { doc: JSON.parse(text), style: { indent, inline }, text };
}

const numeric = (v: Json): boolean => Array.isArray(v) && v.every((x) => typeof x === "number" || (Array.isArray(x) && x.length > 0 && x.every((y: Json) => typeof y === "number")));

/** 🖨️ The text of a document in a {@link Style}. */
export function serialise(doc: Json, style: Style): string {
  if (style.indent === undefined) return `${JSON.stringify(doc)}\n`;
  if (style.inline === "none") return `${JSON.stringify(doc, null, style.indent)}\n`;
  const step = " ".repeat(style.indent);
  const out = (v: Json, pad: string, key: string | undefined): string => {
    if (v === null || typeof v !== "object") return JSON.stringify(v);
    if (Array.isArray(v)) {
      if (v.length === 0) return "[]";
      if (style.inline === "numeric" ? numeric(v) : (key === "vertices" || key === "triangles") && numeric(v)) return JSON.stringify(v);
      return `[\n${v.map((x) => `${pad}${step}${out(x, pad + step, undefined)}`).join(",\n")}\n${pad}]`;
    }
    const keys = Object.keys(v).filter((k) => v[k] !== undefined);
    if (keys.length === 0) return "{}";
    return `{\n${keys.map((k) => `${pad}${step}${JSON.stringify(k)}: ${out(v[k], pad + step, k)}`).join(",\n")}\n${pad}}`;
  };
  return `${out(doc, "", undefined)}\n`;
}

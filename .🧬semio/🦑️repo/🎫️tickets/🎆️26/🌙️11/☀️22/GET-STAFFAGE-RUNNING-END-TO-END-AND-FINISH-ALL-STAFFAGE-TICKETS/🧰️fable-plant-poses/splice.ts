/** ✂️ Edits of single values in the text of a JSON document, so that every byte outside the edited values stays as the file has it: the span of the value a path reaches, the spans of the members of an object and of the elements of an array, and values written in the manner of a neighbour (on one line or indented, with or without spaces).
 * @see ./bodies.ts */

export type Span = { readonly start: number; readonly end: number };
export type Member = Span & { readonly key: string; readonly keyStart: number };

const WHITE = new Set([" ", "\t", "\r", "\n"]);

/** ⏭️ The index of the first character at or after `i` that is not white space. */
export function skip(text: string, i: number): number {
  while (WHITE.has(text[i]!)) i++;
  return i;
}

/** 🔚 The index after the JSON value that starts at `i`. */
export function endOf(text: string, i: number): number {
  const c = text[i]!;
  if (c === '"') {
    for (i++; text[i] !== '"'; i++) if (text[i] === "\\") i++;
    return i + 1;
  }
  if (c !== "{" && c !== "[") {
    while (i < text.length && !",]}".includes(text[i]!) && !WHITE.has(text[i]!)) i++;
    return i;
  }
  let depth = 0;
  for (; ; i++) {
    const ch = text.charCodeAt(i);
    if (ch === 34) {
      for (i++; text.charCodeAt(i) !== 34; i++) if (text.charCodeAt(i) === 92) i++;
    } else if (ch === 123 || ch === 91) depth++;
    else if (ch === 125 || ch === 93) {
      if (--depth === 0) return i + 1;
    }
  }
}

/** 🗝️ The members of the object that starts at `start`. */
export function members(text: string, start: number): Member[] {
  const out: Member[] = [];
  let i = skip(text, start + 1);
  while (text[i] !== "}") {
    const keyEnd = endOf(text, i);
    const valueStart = skip(text, skip(text, keyEnd) + 1);
    const valueEnd = endOf(text, valueStart);
    out.push({ key: JSON.parse(text.slice(i, keyEnd)) as string, keyStart: i, start: valueStart, end: valueEnd });
    i = skip(text, valueEnd);
    if (text[i] === ",") i = skip(text, i + 1);
  }
  return out;
}

/** 📚 The elements of the array that starts at `start`. */
export function elements(text: string, start: number): Span[] {
  const out: Span[] = [];
  let i = skip(text, start + 1);
  while (text[i] !== "]") {
    const end = endOf(text, i);
    out.push({ start: i, end });
    i = skip(text, end);
    if (text[i] === ",") i = skip(text, i + 1);
  }
  return out;
}

/** 🔎 The span of the value that `path` (keys and indices) reaches from the value that starts at `start`. */
export function span(text: string, start: number, path: readonly (string | number)[]): Span {
  start = skip(text, start);
  if (path.length === 0) return { start, end: endOf(text, start) };
  const [head, ...rest] = path;
  if (text[start] === "{") {
    let i = skip(text, start + 1);
    while (text[i] !== "}") {
      const keyEnd = endOf(text, i);
      const valueStart = skip(text, skip(text, keyEnd) + 1);
      if (text.slice(i + 1, keyEnd - 1) === head) return span(text, valueStart, rest);
      i = skip(text, endOf(text, valueStart));
      if (text[i] === ",") i = skip(text, i + 1);
    }
    throw new Error(`no member ${String(head)}`);
  }
  return span(text, elements(text, start)[head as number]!.start, rest);
}

/** 🖨️ A value on one line, with a space after colons and commas when `spaced`. */
export function compact(value: unknown, spaced: boolean): string {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const [comma, colon] = spaced ? [", ", ": "] : [",", ":"];
  if (Array.isArray(value)) return `[${value.map((x) => compact(x, spaced)).join(comma)}]`;
  return `{${Object.entries(value).filter(([, v]) => v !== undefined).map(([k, v]) => `${JSON.stringify(k)}${colon}${compact(v, spaced)}`).join(comma)}}`;
}

/** 🪞 A value written in the manner of the neighbour whose text starts at `at`: indented like it when it spans lines (arrays of numbers and of names on one line), else on one line with its spacing. */
export function like(text: string, at: Span, value: unknown): string {
  const sample = text.slice(at.start, at.end);
  const spaced = /": /.test(sample);
  if (!sample.includes("\n")) return compact(value, spaced);
  const pad = text.slice(text.lastIndexOf("\n", at.start) + 1, at.start).replace(/\S.*$/, "");
  const inner = /\n([ \t]*)\S/.exec(sample)![1]!;
  const step = inner.slice(pad.length) || " ";
  const flat = (v: unknown): boolean => Array.isArray(v) && v.every((x) => typeof x !== "object" || x === null || (Array.isArray(x) && x.every((y) => typeof y === "number")));
  const out = (v: unknown, indent: string): string => {
    if (v === null || typeof v !== "object" || flat(v)) return compact(v, true);
    if (Array.isArray(v)) return `[\n${v.map((x) => `${indent}${step}${out(x, indent + step)}`).join(",\n")}\n${indent}]`;
    return `{\n${Object.entries(v).filter(([, x]) => x !== undefined).map(([k, x]) => `${indent}${step}${JSON.stringify(k)}: ${out(x, indent + step)}`).join(",\n")}\n${indent}}`;
  };
  return out(value, pad);
}

/** 🧵 The text of an array whose elements are given as kept spans of the old text or as new values, in the manner of the old array. */
export function rewriteArray(text: string, array: Span, items: readonly (Span | { readonly value: unknown })[]): string {
  const old = elements(text, array.start);
  if (old.length === 0) throw new Error("an empty array has no manner to follow");
  const head = text.slice(array.start, old[0]!.start);
  const tail = text.slice(old.at(-1)!.end, array.end);
  const between = old.length > 1 ? text.slice(old[0]!.end, old[1]!.start) : `,${head.slice(1)}`;
  return `${head}${items.map((item) => ("value" in item ? like(text, old[0]!, item.value) : text.slice(item.start, item.end))).join(between)}${tail}`;
}

/** 🩹 The text with the given replacements applied (spans of the old text, none overlapping). */
export function apply(text: string, edits: readonly (Span & { readonly text: string })[]): string {
  let out = text;
  for (const edit of [...edits].sort((a, b) => b.start - a.start)) out = out.slice(0, edit.start) + edit.text + out.slice(edit.end);
  return out;
}

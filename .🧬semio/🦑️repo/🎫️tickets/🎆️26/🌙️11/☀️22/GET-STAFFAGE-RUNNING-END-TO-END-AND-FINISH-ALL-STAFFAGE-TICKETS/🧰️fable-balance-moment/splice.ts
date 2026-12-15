/** 🧵️ Rewrites values of a JSON text at given paths and keeps every other byte: the span of each value is found by scanning the text, replaced by `JSON.stringify` of the new value at the indentation of its place, and the result is proven to parse to the expected document.
 *
 * @see ../🧰️fable-balance-a/splice.ts — `spanOf`, the scanner */
import { spanOf } from "../🧰️fable-balance-a/splice.ts";

/** ✏️ One replacement: the path of member names and array indices and the new value. */
export type Edit = { readonly path: readonly (string | number)[]; readonly value: unknown };

/** 🪡️ The text with every edit applied; throws when the result does not parse to `expected`. */
export function splice(text: string, edits: readonly Edit[], expected: unknown): string {
  const unit = /^\{\n( +)"/.exec(text)![1]!.length;
  const spans = edits.map((edit) => ({ edit, span: spanOf(text, edit.path) })).sort((a, b) => b.span[0] - a.span[0]);
  let out = text;
  for (const { edit, span } of spans) out = out.slice(0, span[0]) + JSON.stringify(edit.value, null, unit).replaceAll("\n", `\n${" ".repeat(unit * edit.path.length)}`) + out.slice(span[1]);
  if (JSON.stringify(JSON.parse(out)) !== JSON.stringify(expected)) throw new Error("the spliced text does not parse to the edited document");
  return out;
}

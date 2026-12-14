/** 🧵️ The trial copy of a catalog file with a few clips and poses replaced and every other byte kept: the file is read as text, the text span of each replaced clip or pose is found by scanning the JSON, and only those spans are rewritten (indented by the unit the file starts with). Before the copy is written it is proven to parse to the edited asset and to differ from its base in nothing but the named clips and poses.
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts — `read` and `writeTrial`, which need a file written by `JSON.stringify` alone */
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";

/** 📄️ A catalog file read for a trial copy: its text, its document and the first sixteen digits of its digest. */
export type Base = { readonly file: string; readonly text: string; readonly doc: { asset: any }; readonly digest: string };

/** 📖️ Reads a catalog file. */
export function readBase(file: string): Base {
  const text = readFileSync(file, "utf8");
  return { file, text, doc: JSON.parse(text), digest: createHash("sha256").update(readFileSync(file)).digest("hex").slice(0, 16) };
}

function skipSpace(text: string, i: number): number {
  while (/\s/.test(text[i]!)) i++;
  return i;
}

function endOfString(text: string, i: number): number {
  for (i++; text[i] !== '"'; i++) if (text[i] === "\\") i++;
  return i + 1;
}

function endOfValue(text: string, i: number): number {
  if (text[i] === '"') return endOfString(text, i);
  if (text[i] !== "{" && text[i] !== "[") {
    while (!/[\s,\]}]/.test(text[i]!)) i++;
    return i;
  }
  let depth = 0;
  for (; ; i++) {
    if (text[i] === '"') i = endOfString(text, i) - 1;
    else if (text[i] === "{" || text[i] === "[") depth++;
    else if ((text[i] === "}" || text[i] === "]") && --depth === 0) return i + 1;
  }
}

/** 🔎️ The text span of the value at a path of member names and array indices. */
export function spanOf(text: string, path: readonly (string | number)[]): [number, number] {
  let i = skipSpace(text, 0);
  for (const step of path) {
    i = skipSpace(text, i + 1);
    for (let index = 0; ; index++) {
      if (typeof step === "string") {
        const end = endOfString(text, i);
        const name = JSON.parse(text.slice(i, end));
        i = skipSpace(text, skipSpace(text, end) + 1);
        if (name === step) break;
      } else if (index === step) break;
      i = skipSpace(text, endOfValue(text, i));
      if (text[i] !== ",") throw new Error(`no ${String(step)} in ${path.join(".")}`);
      i = skipSpace(text, i + 1);
    }
  }
  return [i, endOfValue(text, i)];
}

/** 💾️ Writes the trial copy `<out>` with the digest of its base in `<out without .json>.base`: the named clips and poses of `asset` replace those of the base, nothing else may differ. */
export function writeSpliced(base: Base, asset: any, out: string, allowed: { readonly clips: readonly string[]; readonly poses?: readonly string[] }): void {
  const before = base.doc.asset;
  for (const member of new Set([...Object.keys(before), ...Object.keys(asset)])) if (member !== "clips" && member !== "poses" && JSON.stringify(before[member]) !== JSON.stringify(asset[member])) throw new Error(`member "${member}" changed`);
  const unit = /^\{\n( +)"/.exec(base.text)![1]!.length;
  const edits: { span: [number, number]; value: unknown }[] = [];
  for (const [member, ids] of [["clips", allowed.clips], ["poses", allowed.poses ?? []]] as const) {
    if (before[member].length !== asset[member].length) throw new Error(`${member} count changed`);
    before[member].forEach((item: any, index: number) => {
      if (item.id !== asset[member][index].id) throw new Error(`${member} order changed`);
      if (JSON.stringify(item) === JSON.stringify(asset[member][index])) return;
      if (!ids.includes(item.id)) throw new Error(`${member} "${item.id}" changed`);
      edits.push({ span: spanOf(base.text, ["asset", member, index]), value: asset[member][index] });
    });
  }
  let text = base.text;
  for (const { span, value } of edits.sort((a, b) => b.span[0] - a.span[0])) {
    const lead = " ".repeat(unit * 3);
    text = text.slice(0, span[0]) + JSON.stringify(value, null, unit).replaceAll("\n", `\n${lead}`) + text.slice(span[1]);
  }
  if (JSON.stringify(JSON.parse(text)) !== JSON.stringify({ ...base.doc, asset })) throw new Error("the spliced text does not parse to the edited asset");
  writeFileSync(out, text);
  writeFileSync(out.replace(/\.json$/, ".base"), `${base.digest}\n`);
  console.log(`spliced ${edits.length} clips and poses, ${text.length - base.text.length} characters more than the base`);
}

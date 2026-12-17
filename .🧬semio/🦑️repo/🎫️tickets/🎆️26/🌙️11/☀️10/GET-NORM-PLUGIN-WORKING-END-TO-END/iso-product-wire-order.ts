import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations");
const apply = process.argv.includes("--apply");
let files = 0;
let products = 0;
const endOf = (text: string, start: number): number => {
  let depth = 0;
  let quoted = false;
  let escaped = false;
  for (let i = start; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (escaped) escaped = false;
      else if (c === "\\") escaped = true;
      else if (c === '"') quoted = false;
    } else if (c === '"') quoted = true;
    else if (c === "{" || c === "[") depth++;
    else if ((c === "}" || c === "]") && --depth === 0) return i + 1;
  }
  throw new Error("Unclosed JSON value");
};
const scan = (directory: string): void => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = `${directory}/${entry.name}`;
    if (entry.isDirectory()) { scan(path); continue; }
    if (!/\.(before|after|mutation|diff)\.json$/.test(path)) continue;
    let text = readFileSync(path, "utf8");
    const original = text;
    const starts = [...text.matchAll(/^([ \t]*)"type5": /gm)].map((match) => ({ index: match.index!, indent: match[1]! }));
    for (const { index, indent } of starts.reverse()) {
      const valueStart = index + indent.length + '"type5": '.length;
      const valueEnd = text[valueStart] === "{" ? endOf(text, valueStart) : valueStart + 4;
      if (!/^,\n\s*"id": /.test(text.slice(valueEnd))) continue;
      const objectStart = text.lastIndexOf("{", index);
      const objectEnd = endOf(text, objectStart);
      const tail = text.slice(valueEnd + 2, objectEnd);
      if (!/\n\s*"staticProperties": \[/.test(tail)) continue;
      const close = text.lastIndexOf("\n", objectEnd - 1);
      const field = text.slice(index, valueEnd);
      text = text.slice(0, close) + `,\n${field}` + text.slice(close);
      text = text.slice(0, index) + text.slice(valueEnd + 2);
      products++;
    }
    if (text !== original) {
      JSON.parse(text);
      files++;
      if (apply) writeFileSync(path, text);
    }
  }
};
scan(root);
console.log(`${apply ? "Updated" : "Would update"} ${products} product rows in ${files} files`);

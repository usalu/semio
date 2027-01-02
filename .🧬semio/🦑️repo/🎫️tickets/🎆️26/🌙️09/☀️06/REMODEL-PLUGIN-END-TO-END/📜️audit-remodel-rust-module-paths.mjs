import { existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { createInterface } from "node:readline";
import { Readable } from "node:stream";

const args = process.argv.slice(2);
const includes = args.includes("--includes");
const roots = args.filter(root => root !== "--includes");
if (!roots.length) throw Error("Provide source roots to audit.");
const pattern = includes
  ? String.raw`\binclude(?:_str|_bytes)?!\s*\(\s*"[^"\r\n]+"\s*[,)]`
  : String.raw`^#\[path\s*=\s*"[^"\r\n]+"\]\s*\n(?:#\[[^\r\n]+\]\s*\n)*(?:pub\([^)]+\) |pub )?mod\s+[A-Za-z0-9_]+\s*;`;
const child = Bun.spawn(["rg", "--json", "-U", "-g", "*.rs", pattern, ...roots], { stdout: "pipe", stderr: "inherit" });
const stream = createInterface({ input: Readable.fromWeb(child.stdout), crlfDelay: Infinity });
const unresolved = [];
let tested = 0;
for await (const line of stream) {
  const row = JSON.parse(line);
  if (row.type !== "match") continue;
  const file = row.data.path.text;
  for (const match of row.data.submatches) {
    const quoted = match.match.text.match(/"([^"\r\n]+)"/u)?.[1];
    if (!file || !quoted) continue;
    const path = quoted.replace(/\\u\{([0-9a-f]{1,6})\}/giu, (_, digits) => String.fromCodePoint(Number.parseInt(digits, 16)));
    tested++;
    if (!existsSync(resolve(dirname(file), path))) unresolved.push({ file, path, sourceLine: row.data.line_number });
  }
}
const status = await child.exited;
if (status !== 0 && status !== 1) throw Error("Source path scan exited with " + status);
console.log(JSON.stringify({ kind: includes ? "static includes" : "explicit modules", tested, unresolved }, null, 2));

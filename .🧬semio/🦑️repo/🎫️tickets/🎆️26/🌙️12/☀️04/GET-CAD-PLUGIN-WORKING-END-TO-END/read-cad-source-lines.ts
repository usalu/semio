import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";
import { isAbsolute, relative, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const path = resolve(root, process.argv[3] ?? "");
const within = relative(root, path);
if (within.startsWith("..") || isAbsolute(within) || !within) throw Error("Source inspection must remain within the requested checkout");
const match = new RegExp(process.argv[4] ?? ".", "u");
const maximum = Math.min(60, Number(process.argv[5] ?? 12));
const start = Number(process.argv[6] ?? 1);
const input = createReadStream(path);
let number = 0, count = 0;
try {
  for await (const line of createInterface({ input })) {
    number++;
    if (number < start || !match.test(line)) continue;
    console.log(`${number} ${line.slice(0, 900)}`);
    if (++count >= maximum) break;
  }
} finally {
  input.destroy();
}

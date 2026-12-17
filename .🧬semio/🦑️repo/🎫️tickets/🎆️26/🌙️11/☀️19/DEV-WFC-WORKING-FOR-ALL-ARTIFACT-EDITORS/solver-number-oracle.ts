import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const leaf = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
const { wfc2dSolverToText, wfc2dSolverFromText } = await import(pathToFileURL(join(process.cwd(), leaf)).href);
const buffer = new DataView(new ArrayBuffer(8));
const values = new Map<string, number>();
function add(word: bigint): void {
  buffer.setBigUint64(0, word);
  const number = buffer.getFloat64(0);
  if (Number.isFinite(number) && number > 1) values.set(word.toString(16), number);
}
let state = 0xc0ffeea5bc12d34fn;
for (let index = 0; index < 24000; index++) {
  state = BigInt.asUintN(64, state * 6364136223846793005n + 1n);
  add(0x3ff0000000000000n + state % 0x4000000000000000n);
}
for (const value of [1.0000000000000002, 1.5, 1e21, Number.MAX_VALUE, 123456789012345.625, 1000000000000000128]) {
  buffer.setFloat64(0, value);
  add(buffer.getBigUint64(0));
}
const native = spawnSync(process.argv[2]!, [], {
  input: [...values.keys()].join("\n") + "\n",
  encoding: "utf8",
  maxBuffer: 8 * 1024 * 1024,
});
if (native.status !== 0) throw new Error(native.stderr || native.error?.message);
const display = native.stdout.trimEnd().split("\n");
let index = 0;
for (const [word, factor] of values) {
  const solver = { heuristic: "mrv", restart: { kind: "geometric", base: 1n, factor }, maxAttempts: 2 };
  const expected = ["mrv", "", "geometric", "1", display[index++], "2"].join(";");
  const actual = wfc2dSolverToText(solver);
  if (actual !== expected || wfc2dSolverFromText(expected).restart.factor !== factor) {
    throw new Error(word + " expected " + expected + " but got " + actual);
  }
}
console.log("Matched Rust Display and round-tripped " + values.size + " binary64 restart factors.");

/** ⚖️ The merged core answers the same as the original; binaryen assembles and validates, the engine executes. run: MERGE_FUNCTIONS=<binary> bun test ./merge-functions.test.ts */
import { expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import binaryen from "binaryen";

const module = binaryen.parseText(readFileSync(join(import.meta.dir, "merge-functions.wat"), "utf8"));
module.setFeatures(binaryen.Features.All);
const original = module.emitBinary();
module.dispose();

const folder = mkdtempSync(join(tmpdir(), "merge-functions-"));
const input = join(folder, "in.wasm"), output = join(folder, "out.wasm"), list = join(folder, "map.tsv");
await Bun.write(input, original);
execFileSync(process.env.MERGE_FUNCTIONS!, [input, output, list]);
const merged = new Uint8Array(readFileSync(output));
const groups = readFileSync(list, "utf8").trim().split("\n").map(line => line.split("\t")[1]!.split(" ").map(Number));
rmSync(folder, { recursive: true, force: true });

function answers(bytes: Uint8Array) {
  const notes: number[] = [];
  const { exports } = new WebAssembly.Instance(new WebAssembly.Module(bytes), { env: { note: (value: number) => notes.push(value) } });
  const calls = Object.entries(exports).flatMap(([name, value]) => typeof value !== "function" ? [] : [0, 1, 4, 5, 7].map(argument => {
    try { return [name, argument, value(argument)]; } catch (error) { return [name, argument, (error as Error).constructor.name, (error as Error).message]; }
  }));
  const table = exports.table as WebAssembly.Table;
  return { notes, calls, memory: new Uint32Array((exports.memory as WebAssembly.Memory).buffer, 0, 1)[0], filled: Array.from({ length: table.length }, (_, slot) => table.get(slot) === null ? null : table.get(slot)(3)) };
}

test("the merged core is valid and smaller", () => {
  expect(WebAssembly.validate(merged)).toBe(true);
  const read = binaryen.readBinary(merged);
  read.setFeatures(binaryen.Features.All);
  expect(read.validate()).toBe(1);
  read.dispose();
  expect(merged.length).toBeLessThan(original.length);
});

test("every export, table slot, trap and the start function answer as before", () => {
  expect(answers(merged)).toEqual(answers(original));
});

test("only equal functions merge", () => {
  const sizes = groups.map(group => group.length).filter(size => size > 1).sort();
  expect(sizes).toEqual([2, 2, 2, 2, 2, 2, 2, 2]);
  expect(groups.reduce((sum, group) => sum + group.length, 0)).toBe(21);
});

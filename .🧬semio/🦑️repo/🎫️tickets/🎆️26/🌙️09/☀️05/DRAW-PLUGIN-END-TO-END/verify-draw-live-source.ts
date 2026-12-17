import assert from "node:assert/strict";
import { join, resolve } from "node:path";

/** 🧾 Checks a pinned Draw publication against its current authored source roster. */
const [staged, component, output] = Bun.argv.slice(2);
assert(staged && output && /^[a-f0-9]{64}$/u.test(component ?? ""));
const root = process.cwd();
const receiptModule = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
const { readComponentSourceVerdictV1 } = await import(join(root, receiptModule));
const moduleDirectory = resolve(root, staged);
const receiptPath = join(moduleDirectory, "🧾️receipt.json");
const readReceipt = () => Bun.file(receiptPath).json();
const receipt = await readReceipt();
assert.equal(receipt.wasmSha256, component);
const verdict = readComponentSourceVerdictV1(moduleDirectory, root);
assert.deepEqual(await readReceipt(), receipt, "Publication changed during source verification");
await Bun.write(output, JSON.stringify({ receipt, verdict }, null, 2));
console.log(verdict.kind);
assert(verdict.kind === "current", "Published Draw source roster no longer matches the workspace");

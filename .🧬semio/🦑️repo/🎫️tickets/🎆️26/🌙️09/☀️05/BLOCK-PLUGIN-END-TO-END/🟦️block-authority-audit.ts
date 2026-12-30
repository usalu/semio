/** 🔏️ Runs the Block package's own publication-authority law without its example suites or the project graph: the audit script's text with the child test run left out. */
import { dirname, resolve } from "node:path";

const root = process.cwd();
const test = resolve(root, "✏️s/🔌️plugins/🧱️block/🧪️tests/🔬️typescript-package-commands/🟦️.ts");
const source = await Bun.file(test).text();
const skipped = source.replace(/runCmd\(process\.execPath, \["test"[^\n]*\n/, "");
if (skipped === source) throw new Error("the example run was not found");
const module = resolve(dirname(test), ".block-authority-oracle.ts");
await Bun.write(module, skipped);
try {
  const { runTestScript } = await import(module);
  await runTestScript({ root: resolve(root, "✏️s/🔌️plugins/🧱️block/📦️packages/🟦️typescript"), repoRoot: root });
} finally {
  await Bun.file(module).delete();
}

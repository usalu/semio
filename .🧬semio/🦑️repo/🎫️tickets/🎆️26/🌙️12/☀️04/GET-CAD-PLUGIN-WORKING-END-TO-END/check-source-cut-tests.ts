import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const suite = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🧪️tests/🟦️.ts");
const child = Bun.spawn([process.execPath, "test", "--max-concurrency=1", suite], {
  cwd: root,
  stdout: "inherit",
  stderr: "inherit",
});
process.exitCode = await child.exited;

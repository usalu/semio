import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const mcp = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp");
const suites = {
  gateway: [
    "📡️stdio/🚪️gateway/🧪️tests/protocol-ready.test.ts",
    "📡️stdio/🚪️gateway/🧪️tests/async-settlement.test.ts",
  ],
  capacity: ["📡️stdio/🎟️capacity/🧪️tests/serving.test.ts"],
  temporary: ["📦️binary/🧹️temporary/🧪️tests/🟦️.test.ts"],
  staging: ["📡️stdio/🚪️gateway/🧪️tests/🟦️.ts"],
  publication: [
    "📡️stdio/🏗️staging/🧪️tests/🧾️publication/capacity.test.ts",
    "📡️stdio/🏗️staging/🧪️tests/🧾️publication/🟦️.ts",
    "🧪️tests/🔭️publication-observe/🟦️.ts",
    "🧪️tests/🔭️publication-revalidate/🟦️.ts",
  ],
} as const;
const requested = process.argv.slice(2) as (keyof typeof suites)[];
for (const suite of requested) {
  if (!Object.hasOwn(suites, suite)) throw Error(`Unknown suite: ${suite}`);
  const child = Bun.spawn([process.execPath, "test", "--max-concurrency=1", ...suites[suite].map(file => resolve(mcp, file))], {
    cwd: root,
    stdout: "inherit",
    stderr: "inherit",
  });
  const code = await child.exited;
  if (code !== 0) process.exitCode = code;
}

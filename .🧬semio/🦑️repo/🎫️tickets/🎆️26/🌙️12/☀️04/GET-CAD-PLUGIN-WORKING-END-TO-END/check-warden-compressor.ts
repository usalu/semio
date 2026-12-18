import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const base = resolve(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🪓️memory-safety");
const suites = process.argv[2] === "all" ? ["compressor-headroom.test.ts", "🟦️.test.ts", "protected.test.ts", "critical-headroom.test.ts", "churn-footprint.test.ts"] : ["compressor-headroom.test.ts"];
const child = Bun.spawn([process.execPath, "test", "--max-concurrency=1", ...suites.map(file => resolve(base, file))], {
  cwd: root,
  stdout: "inherit",
  stderr: "inherit",
});
process.exitCode = await child.exited;

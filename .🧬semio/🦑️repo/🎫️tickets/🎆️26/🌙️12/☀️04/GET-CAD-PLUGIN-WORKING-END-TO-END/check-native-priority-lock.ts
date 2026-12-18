import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const root = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const suites = ["🎫️gate/📖️status/🧪️tests/🔝️priority.test.ts", "🧪️tests/🚪️gate/🟦️.ts"];
const repo = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const storage = ["📸️snapshot/🧪️tests/🏠️host-pressure/🏠️stages.test.ts", "🏛️sealed/🚦️trampoline/🧪️tests/refresh-idle.test.ts"];
await mkdir(generated, { recursive: true });
const directory = await mkdtemp(join(generated, "priority-"));
try {
  const selection = process.argv[2] === "storage" ? storage.map(file => join(repo, file))
    : [...suites.map(file => join(root, file)), "-t", "priority updates|stale-lock breaker"];
  const child = Bun.spawn([process.execPath, "test", ...selection], { env: { ...process.env, TMPDIR: directory, TEMP: directory }, stdout: "inherit", stderr: "inherit" });
  process.exitCode = await child.exited;
} finally {
  await rm(directory, { recursive: true, force: true });
}

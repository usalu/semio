import { mkdtempSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";

const [binary, scratch] = process.argv.slice(2).map(argument => resolve(argument));
const root = process.cwd();
const workingDirectory = mkdtempSync(resolve(scratch, "compiler-neutral-"));
try {
  const result = spawnSync(binary, [], {
    cwd: workingDirectory,
    env: { ...process.env, CARGO_MANIFEST_DIR: root },
    stdio: "inherit",
  });
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  rmSync(workingDirectory, { recursive: true, force: true });
}

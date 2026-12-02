import { spawnSync } from "node:child_process";
import { join } from "node:path";

const [binary, test, mode] = process.argv.slice(2);
const trace = mode !== "--without-trace";
if (!binary || !test || (trace && process.platform !== "darwin")) {
  throw Error("Usage: observe-norm-release.ts <test-binary> <test-filter> [--without-trace]");
}
const environment = { ...process.env };
if (trace) {
  const observer = join(import.meta.dir, "🗑️generated", "observe-norm-release.dylib");
  const compile = spawnSync(process.env.CC ?? "clang", [
    "-std=c11", "-O2", "-dynamiclib", join(import.meta.dir, "observe-norm-release.c"), "-o", observer,
  ], { stdio: "inherit" });
  if (compile.error) throw compile.error;
  if (compile.status !== 0) process.exit(compile.status ?? 1);
  environment.DYLD_INSERT_LIBRARIES = observer;
}
const result = spawnSync(binary, [test, "--nocapture", "--test-threads=1"], {
  stdio: "inherit",
  env: environment,
});
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;

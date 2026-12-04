import { spawn } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = process.cwd();
const log = readFileSync(join(ticket, "🗑️generated", "native-map-local-v23.log"), "utf8");
const native = log.match(/^\s*Running unittests [^\n]+? \((\/[^\n]+)\)$/m)?.[1];
const lane = resolve(root, ".cache", "b", "r", "m", "u", "l");
const copied = join(ticket, "🗑️generated", "native-map-v23-replay-arm64");
const target = existsSync(copied) ? copied : native;
if (!native || relative(lane, native).startsWith("..") || !statSync(target).isFile()) {
  throw new Error("The verified V23 native test executable is unavailable");
}

const test = "map_window_ownership::gis_map_window_ownership_runtime_isolates_renders_and_reopens_two_map_windows";
const trace = spawn("/usr/bin/lldb", [
  "--batch", "--no-lldbinit",
  "-o", "settings set target.disable-aslr false",
  "-o", 'breakpoint set --func-regex "semio_framework_value_native_.*::(source|defaults)::invalid$"',
  "-o", "run",
  "-o", "thread backtrace -c 30",
  "--", target, "--exact", test, "--nocapture", "--test-threads=1",
], { stdio: "inherit", env: { ...process.env, RUST_MIN_STACK: "268435456" } });

const timer = setTimeout(() => trace.kill("SIGTERM"), 120_000);
const signal = () => trace.kill("SIGTERM");
process.on("SIGINT", signal);
process.on("SIGTERM", signal);
try {
  const code = await new Promise((finish, reject) => {
    trace.once("error", reject);
    trace.once("close", (status) => finish(status ?? 1));
  });
  process.exitCode = code;
} finally {
  clearTimeout(timer);
  process.off("SIGINT", signal);
  process.off("SIGTERM", signal);
}

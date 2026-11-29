import { readFile } from "node:fs/promises";
import { join } from "node:path";

/** 🪐️ Builds a connected playground component on the warmed prototype lane. */
const target = "wasm32-wasip2";
const plugin = process.argv[2] ?? "space";
if (plugin !== "space" && plugin !== "stdio") throw new Error("Select the Space host or Stdio dependency");
const root = process.cwd();
const configuration = Bun.TOML.parse(await readFile(join(root, ".cargo/config.toml"), "utf8")) as { target: Record<string, { rustflags: string[] }> };
const flags = configuration.target[target]!.rustflags.map(flag => flag === "threads=0" ? "threads=1" : flag);
const profile = ['inherits="dev"', 'opt-level="z"', "debug=0", "codegen-units=16", "incremental=false", 'lto="off"', 'strip="none"'].flatMap(setting => ["--config", `profile.prototype.${setting}`]);
const child = Bun.spawn([
  Bun.which("python3") ?? Bun.which("python") ?? "python", join(import.meta.dir, "check-current-build.py"), "lane-w",
  ...profile, "--config", `target.${target}.rustflags=${JSON.stringify(flags)}`,
  "build", "--manifest-path", join(root, "🌎️hub/Cargo.toml"), "-p", `semio-hub-${plugin}-component`,
  "--lib", "--target", target, "--profile", "prototype",
], { cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child.kill(signal));
process.exitCode = await child.exited;


import { join } from "node:path";

/** 🪐️ Builds a connected playground component on the warmed prototype lane. */
const target = "wasm32-wasip2";
const plugin = process.argv[2] ?? "space";
if (plugin !== "space" && plugin !== "stdio") throw new Error("Select the Space host or Stdio dependency");
const child = Bun.spawn([
  "repo", "cargo", "--store=shared", "--configuration=prototype", "--",
  "build", "--manifest-path", join(process.cwd(), "🌎️hub/Cargo.toml"), "-p", `semio-hub-${plugin}-component`,
  "--lib", "--target", target, "--profile", "prototype",
], { cwd: process.cwd(), stdin: "ignore", stdout: "inherit", stderr: "inherit" });
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child.kill(signal));
process.exitCode = await child.exited;


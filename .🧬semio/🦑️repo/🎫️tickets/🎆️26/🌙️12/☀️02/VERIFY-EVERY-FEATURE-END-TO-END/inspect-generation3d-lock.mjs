import { copyFile, mkdtemp, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = resolve("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d");
const output = await mkdtemp(fileURLToPath(new URL("./🗑️generated/gen3d-lock-", import.meta.url)));
const lock = resolve(output, "Cargo.lock");
await copyFile(resolve(workspace, "Cargo.lock"), lock);
const original = Bun.TOML.parse(await readFile(lock, "utf8"));
const rustc = "C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe";
const env = { ...process.env, CARGO_HOME: "J:/t/codex-fem-camera/cargo", CARGO_BUILD_RUSTC: rustc, RUSTC: rustc, CARGO_CACHE_AUTO_CLEAN_FREQUENCY: "never" };
const child = Bun.spawn(["repo", "tools", "exec", "--light", "cargo", "--", "metadata", "-Z", "unstable-options", "--offline", "--lockfile-path", lock, "--format-version", "1"], { cwd: workspace, env, stdout: "ignore", stderr: "inherit" });
const status = await child.exited;
if (status) process.exit(status);
const updated = Bun.TOML.parse(await readFile(lock, "utf8"));
const key = (entry) => `${entry.name} ${entry.version} ${entry.source ?? "local"}`;
const before = new Map(original.package.map((entry) => [key(entry), entry]));
const after = new Map(updated.package.map((entry) => [key(entry), entry]));
for (const name of new Set([...before.keys(), ...after.keys()])) {
  if (JSON.stringify(before.get(name)) !== JSON.stringify(after.get(name))) console.log(JSON.stringify({ package: name, before: before.get(name) ?? null, after: after.get(name) ?? null }));
}
console.log(JSON.stringify({ output }));

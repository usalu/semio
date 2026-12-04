import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const workspace = resolve("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d");
const lock = resolve(workspace, "Cargo.lock");
const manifest = resolve(workspace, "Cargo.toml");
const hash = (bytes) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const beforeBytes = await readFile(lock);
const manifestBytes = await readFile(manifest);
const before = Bun.TOML.parse(beforeBytes.toString()).package;
console.log(JSON.stringify({ beforeLock: hash(beforeBytes), manifest: hash(manifestBytes), packageCount: before.length }));
const rustc = "C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe";
const env = { ...process.env, CARGO_HOME: "J:/t/codex-fem-camera/cargo", CARGO_BUILD_RUSTC: rustc, RUSTC: rustc, CARGO_CACHE_AUTO_CLEAN_FREQUENCY: "never", CARGO_BUILD_JOBS: "1" };
async function metadata(locked) {
  const command = ["repo", "tools", "exec", "--light", "cargo", "--", "--config", 'build.rustc-wrapper=""', "metadata", "--offline", "--format-version", "1"];
  if (locked) command.push("--locked");
  const child = Bun.spawn(command, { cwd: workspace, env, stdout: "ignore", stderr: "inherit" });
  return child.exited;
}
const status = await metadata(false);
const afterBytes = await readFile(lock);
const after = Bun.TOML.parse(afterBytes.toString()).package;
const key = (entry) => `${entry.name} ${entry.version} ${entry.source ?? "local"}`;
const old = new Map(before.map((entry) => [key(entry), entry]));
const current = new Map(after.map((entry) => [key(entry), entry]));
for (const name of new Set([...old.keys(), ...current.keys()])) {
  if (JSON.stringify(old.get(name)) !== JSON.stringify(current.get(name))) console.log(JSON.stringify({ package: name, before: old.get(name) ?? null, after: current.get(name) ?? null }));
}
console.log(JSON.stringify({ metadataStatus: status, afterLock: hash(afterBytes), manifestAfter: hash(await readFile(manifest)), packageCount: after.length }));
if (status) process.exit(status);
const locked = await metadata(true);
console.log(JSON.stringify({ lockedStatus: locked, lockedDigest: hash(await readFile(lock)) }));
process.exit(locked);

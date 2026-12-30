import { strict as assert } from "node:assert";
import { join } from "node:path";

type Pins = { stage: string; files: Record<string, string>; live: Record<string, string> };
const pins: Pins = await Bun.file(join(import.meta.dirname, "🗑️generated", "cancellation-c6-receipt.json")).json();
assert.equal(pins.stage, "c6");
const stage = join(import.meta.dirname, "🗑️generated", pins.stage);
const digest = async (path: string) => new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
for (const [path, expected] of Object.entries(pins.live)) assert.equal(await digest(path), expected, path);
for (const [path, expected] of Object.entries(pins.files)) assert.equal(await digest(join(stage, path)), expected, path);
const config = Bun.TOML.parse(await Bun.file("rust-toolchain.toml").text()) as { toolchain: { channel: string } };
const rust = Object.keys(pins.files).filter(path => path.endsWith(".rs"));
assert.equal(rust.length, 5);
for (const path of rust) {
  const file = join(stage, path);
  const check = Bun.spawnSync(["rustup", "run", config.toolchain.channel, "rustfmt",
    "--edition", "2021", "--config", "skip_children=true", "--emit", "stdout", file],
  { stdout: "ignore", stderr: "pipe" });
  assert.equal(check.exitCode, 0, `${path}\n${check.stderr.toString()}`);
  assert.equal(await digest(file), pins.files[path], path);
}
console.log(JSON.stringify({ stage: pins.stage, parsedRustFiles: rust, toolchain: config.toolchain.channel }));

import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const lane = resolve(process.argv[2] ?? ".cache/b/r/m/u/l/qf3ff80/prototype/build");
const unit = process.argv[3] ?? "d996307c3852263a";
const prep = Bun.spawn([process.execPath, join(ticket, "prepare-svg-input-tag-full-retirement.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await prep.exited) process.exit(1);
const directories = new Set();
for await (const file of new Bun.Glob("**/*.{rmeta,dylib}").scan(lane)) directories.add(dirname(join(lane, file)));
const library = join(lane, "semio-framework-value", unit, "out", "libsemio_framework_value-" + unit);
if (!await Bun.file(library + ".rlib").exists() || !await Bun.file(library + ".rmeta").exists()) throw Error("compatible framework artifacts unavailable");
const rust = join(process.env.HOME, ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const binary = join(ticket, "🗑️generated/svg-input-tag-full-retirement-test");
const args = ["--edition=2021", "--crate-name", "svg_full", "--test", "-Awarnings", join(ticket, "🗑️generated/svg-input-tag-full-retirement.rs"), "-o", binary,
    "--extern", "semio_framework_value=" + library + ".rmeta", "--extern", "semio_framework_value=" + library + ".rlib",
    ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
const compile = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
if (await compile.exited) process.exit(1);
const test = Bun.spawn([binary, "--test-threads=1", "--nocapture"], { stdout: "inherit", stderr: "inherit" });
process.exit(await test.exited);

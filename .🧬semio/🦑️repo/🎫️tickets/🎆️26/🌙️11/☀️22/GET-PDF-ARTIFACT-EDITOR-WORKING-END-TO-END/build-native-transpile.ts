import { join } from "node:path";

/** 🔧️ Builds the native component transpile binary through the repository Cargo ingress gate, waiting until no other cargo runs; the binary is then named by `SEMIO_NATIVE_TRANSPILE_BIN` for `stage-pdf-component.ts`.
 * Usage: `bun build-native-transpile.ts` from the workspace root. */
const root = process.cwd();
const manifest = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/Cargo.toml");
while (Bun.spawnSync(["pgrep", "-f", "bin/cargo|bin/rustc"]).exitCode === 0) await Bun.sleep(15000);
const status = await Bun.spawn(["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=2", "--lang=en", "--", "build", "--manifest-path", manifest, "--profile", "prototype"], { cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" }).exited;
if (status !== 0) throw new Error(`native transpile build exited with ${status}`);

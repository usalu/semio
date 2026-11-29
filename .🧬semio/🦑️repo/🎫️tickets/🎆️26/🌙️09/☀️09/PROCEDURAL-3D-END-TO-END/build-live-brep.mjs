/** 🏗️ Builds the live BRep WASI component with the pinned compiler and one local Cargo job. */
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { renderCargoProfileConfigurationV1, appendCargoProfileSelectorsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";

import { openSealedCompilerSource } from "./native-compiler-source.ts";

const workspace = process.cwd();
const sealed = process.env.SEMIO_NATIVE_SOURCE_ROOT && openSealedCompilerSource(process.env.SEMIO_NATIVE_SOURCE_ROOT);
const sourceRoot = sealed?.root ?? workspace;
const kind = process.argv.includes("--math") ? "math" : "brep";
const extension = kind === "math" ? "🧮️math" : "📐️brep";
const owner = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/${extension}/Cargo.toml`;
const packageName = `semio-s-plugin-flow-${kind}-component`;
const target = "wasm32-wasip2";
const mode = "prototype";
const graph = process.argv[2] === "--graph";
const lane = resolve(import.meta.dir, "🗑️generated", graph ? "native-brep-graph" : kind === "math" && process.env.SEMIO_SEPARATE_MATH_BUILD === "1" ? "native-math" : "native-brep");
const toolchain = sealed ? sealed.read("rust-toolchain.toml").bytes.toString("utf8") : readFileSync(join(workspace, "rust-toolchain.toml"), "utf8");
const channel = toolchain.match(/^channel = "([^"]+)"$/m)?.[1];
if (!channel) throw Error("The workspace has no pinned Rust channel");
const found = spawnSync("rustup", ["which", "--toolchain", channel, "rustc"], { encoding: "utf8" });
if (found.status !== 0) throw Error(found.stderr || String(found.error));
const rustc = found.stdout.trim();
const cargo = join(dirname(rustc), process.platform === "win32" ? "cargo.exe" : "cargo");
const version = spawnSync(rustc, ["-V"], { encoding: "utf8" });
if (version.status !== 0) throw Error(version.stderr || String(version.error));

const policy = renderCargoProfileConfigurationV1({ version: 1, mode, target, producer: "artifact", operation: "build", compositions: [packageName] }, owner, "repository");
const build = appendCargoProfileSelectorsV1(["build", "-p", packageName, "--lib", "--offline", "--locked", "-j1", "--manifest-path", owner, "--target", target, "--profile", mode, "--message-format=json"], policy);
const args = process.argv[2] === "--plan" ? ["metadata", "--format-version=1", "--no-deps", "--offline", "--locked", "--manifest-path", owner] : graph ? [...build, "-Z", "unstable-options", "--unit-graph"] : build;
console.log(JSON.stringify({ cargo, rustc: version.stdout.trim(), lane, sourceRoot, sourceSeal: sealed?.seal, profile: policy.plan.target, args }));
mkdirSync(lane, { recursive: true });
const child = Bun.spawn([cargo, ...args], {
  cwd: sourceRoot,
  env: { ...process.env, ...(sealed ? {SEMIO_OFFLOAD_INPUT_ROOT: sourceRoot} : {}), RUSTC: rustc, RUSTC_WRAPPER: "", RUSTC_WORKSPACE_WRAPPER: "", CARGO_HOME: join(workspace, ".cache/b/r/m/cargo/home"), CARGO_TARGET_DIR: lane, CARGO_BUILD_BUILD_DIR: join(lane, "build"), CARGO_INCREMENTAL: "0" },
  stdout: "inherit",
  stderr: "inherit",
});
process.once("SIGTERM", () => child.kill("SIGTERM"));
process.once("SIGINT", () => child.kill("SIGINT"));
process.exitCode = await child.exited;

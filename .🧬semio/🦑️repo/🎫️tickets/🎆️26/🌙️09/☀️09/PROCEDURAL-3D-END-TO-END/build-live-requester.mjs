/** 🏗️ Builds the live procedural or Flow WASI component with the pinned compiler and bounded local Cargo jobs. */
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { renderCargoProfileConfigurationV1, appendCargoProfileSelectorsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import { openSealedCompilerSource } from "./native-compiler-source";

const workspace = process.cwd();
const sealed = process.env.SEMIO_NATIVE_SOURCE_ROOT ? openSealedCompilerSource(process.env.SEMIO_NATIVE_SOURCE_ROOT) : undefined;
const sourceRoot = sealed?.root ?? workspace;
const owner = "🌎️hub/Cargo.toml";
const flow = process.argv.includes("--flow");
const packageName = flow ? "semio-hub-flow-component" : "semio-hub-procedural-component";
const target = "wasm32-wasip2";
const mode = "prototype";
const graph = process.argv[2] === "--graph";
const jobs = process.argv.includes("--jobs=2") ? "-j2" : "-j1";
const defaultLane = flow
  ? resolve(import.meta.dir, "🗑️generated", graph ? "native-flow-graph" : "native-flow")
  : resolve(workspace, graph ? ".cache/g3d-native/prototype-requester-graph" : ".cache/g3d-native/prototype-requester");
const lane = process.env.SEMIO_NATIVE_TARGET_DIR ? resolve(process.env.SEMIO_NATIVE_TARGET_DIR) : defaultLane;
const toolchain = sealed?.read("rust-toolchain.toml").bytes ?? readFileSync(join(sourceRoot, "rust-toolchain.toml"));
const channel = toolchain.toString("utf8").match(/^channel = "([^"]+)"$/m)?.[1];
if (!channel) throw Error("The workspace has no pinned Rust channel");
const found = spawnSync("rustup", ["which", "--toolchain", channel, "rustc"], { encoding: "utf8" });
if (found.status !== 0) throw Error(found.stderr || String(found.error));
const rustc = found.stdout.trim();
const cargo = join(dirname(rustc), process.platform === "win32" ? "cargo.exe" : "cargo");
const version = spawnSync(rustc, ["-V"], { encoding: "utf8" });
if (version.status !== 0) throw Error(version.stderr || String(version.error));

if (!process.env.SEMIO_HOST_CAPACITY_GRANT && process.env.SEMIO_HOST_CAPACITY !== "off" && process.argv[2] !== "--plan") {
  const admitted = Bun.spawnSync(["repo", "capacity", "run", `--memory=${process.env.SEMIO_NATIVE_BUILD_MEGABYTES ?? 4800}`, "--cpu=1", "--", process.execPath, import.meta.path, ...process.argv.slice(2)], { cwd: workspace, stdio: ["inherit", "inherit", "inherit"] });
  process.exit(admitted.exitCode ?? 1);
}

/** 🔄️ Refreshes `Cargo.lock` offline right before `--locked`, so crates other agents added to the hub workspace are not drift; a refresh that fails is real drift and stops the build. */
const refresh = sealed ? { exitCode: 0 } : Bun.spawnSync([cargo, "metadata", "--format-version=1", "--offline", "--manifest-path", owner], { cwd: sourceRoot, stdout: "ignore", stderr: "inherit", env: { ...process.env, RUSTC: rustc, RUSTC_WRAPPER: "", RUSTC_WORKSPACE_WRAPPER: "", CARGO_HOME: join(workspace, ".cache/b/r/m/cargo/home") } });
if (refresh.exitCode !== 0) throw Error("The offline Cargo.lock refresh failed");

const policy = renderCargoProfileConfigurationV1({ version: 1, mode, target, producer: "artifact", operation: "build", compositions: [packageName] }, owner, "repository");
const build = appendCargoProfileSelectorsV1(["build", "-p", packageName, "--lib", "--offline", "--locked", jobs, "--manifest-path", owner, "--target", target, "--profile", mode, "--message-format=json"], policy);
const args = process.argv[2] === "--plan" ? ["metadata", "--format-version=1", "--no-deps", "--offline", "--locked", "--manifest-path", owner] : graph ? [...build, "-Z", "unstable-options", "--unit-graph"] : build;
const compilerWrapper = process.env.SEMIO_NATIVE_COMPILER_WRAPPER;
console.log(JSON.stringify({ cargo, rustc: version.stdout.trim(), lane, sourceRoot, sourceSeal: sealed?.seal, compilerWrapper, profile: policy.plan.target, args }));
mkdirSync(lane, { recursive: true });
const child = Bun.spawn([cargo, ...args], {
  cwd: sourceRoot,
  env: { ...process.env, ...(sealed ? { SEMIO_OFFLOAD_INPUT_ROOT: sourceRoot } : {}), RUSTC: rustc, RUSTC_WRAPPER: compilerWrapper ?? "", RUSTC_WORKSPACE_WRAPPER: "", CARGO_HOME: join(workspace, ".cache/b/r/m/cargo/home"), CARGO_TARGET_DIR: lane, CARGO_BUILD_BUILD_DIR: join(lane, "build"), CARGO_INCREMENTAL: "0" },
  stdout: "inherit",
  stderr: "inherit",
});
process.once("SIGTERM", () => child.kill("SIGTERM"));
process.once("SIGINT", () => child.kill("SIGINT"));
process.exitCode = await child.exited;

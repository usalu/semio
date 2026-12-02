import { spawn } from "node:child_process";
import { createWriteStream } from "node:fs";
import { resolve } from "node:path";

const root = resolve("C:/semio");
const ticket = resolve(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");
const rustc = "C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe";
const env = { ...process.env, CARGO_TARGET_DIR: "G:/t/fwl/target", CARGO_BUILD_BUILD_DIR: "G:/t/fwl/build", TEMP: "G:/t/fwl/tmp", TMP: "G:/t/fwl/tmp", TMPDIR: "G:/t/fwl/tmp", CARGO_INCREMENTAL: "0", CARGO_PROFILE_DEV_DEBUG: "0", CARGO_PROFILE_TEST_DEBUG: "0", CARGO_BUILD_RUSTC: rustc, RUSTC: rustc, RUST_MIN_STACK: "67108864" };
const args = ["tools", "exec", "cargo", "--", "--config", 'build.rustc-wrapper=""', "test", "--offline", "--locked", "--jobs", "1", "--manifest-path", resolve(ticket, "world-host-detached/Cargo.toml"), "--features", "testkit", "--test", "world_host_bridge_empty_build", "--no-run"];
const child = spawn("repo.exe", args, { cwd: root, env, windowsHide: true });
const log = createWriteStream(resolve(ticket, "world-host-detached-build.log"));
child.stdout.pipe(log);
child.stderr.pipe(log);
child.on("error", error => { console.error(error); process.exitCode = 1; });
child.on("exit", code => { console.log(`World host build exited ${code}; see generated log`); process.exitCode = code ?? 1; });

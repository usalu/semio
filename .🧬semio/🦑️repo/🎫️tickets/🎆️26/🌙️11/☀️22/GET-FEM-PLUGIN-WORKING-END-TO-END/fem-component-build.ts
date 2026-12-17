import { closeSync, openSync } from "node:fs";
import { mkdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const generated = join(import.meta.dir, "🗑️generated");
const [target, build, temporary, describer, profile] = process.argv.slice(2, 7).map(path => resolve(path));
const stage = process.argv[7] ?? "fresh-browser";
if (!/^[\w-]+$/u.test(stage)) throw Error("Use a staging name within the ticket output directory");
if (!target || !build || !temporary || !describer || !profile) throw Error("Specify Cargo target, build, temp, describer and profile paths");
const environment = {
  ...process.env,
  CARGO_BUILD_RUSTC: "rustc",
  CARGO_BUILD_RUSTC_WRAPPER: "",
  RUSTC_WRAPPER: "",
  SEMIO_BUILD_MODE: "prototype",
  RUST_MIN_STACK: "134217728",
  CARGO_INCREMENTAL: "0",
  CARGO_UNSTABLE_FEATURE_UNIFICATION: "true",
  CARGO_RESOLVER_FEATURE_UNIFICATION: "selected",
  CARGO_TARGET_DIR: target,
  CARGO_BUILD_BUILD_DIR: build,
  TEMP: temporary,
  TMP: temporary,
  TMPDIR: temporary,
};

async function logged(command: readonly string[], filename: string, cwd: string) {
  const path = join(generated, filename);
  const log = openSync(path, "wx");
  try {
    const child = Bun.spawn([...command], { cwd, env: environment, stdout: log, stderr: log });
    const exitCode = await child.exited;
    return { exitCode, output: await readFile(path, "utf8") };
  } finally {
    closeSync(log);
  }
}

await Promise.all([generated, target, build, temporary].map(path => mkdir(path, { recursive: true })));
const run = new Date().toISOString().replaceAll(/[^\d]/g, "");
const hub = join(root, "🌎️hub");
for (const jobs of [6, 4, 3, 2, 1]) {
  const cargo = await logged([
    "cargo", "build", "--offline", "-j", String(jobs), "--profile", "prototype", "--target", "wasm32-wasip2",
    "-p", "semio-hub-fem-component", "--lib", "--config", profile, "--config", "unstable.build-dir-new-layout=false",
  ], `wasm-${run}-${jobs}.log`, hub);
  if (cargo.exitCode === 0) break;
  if (jobs === 1 || !/STATUS_ACCESS_VIOLATION|0xc0000005/iu.test(cargo.output)) {
    console.error(cargo.output.split(/\r?\n/u).filter(line => /^error/u.test(line)).slice(-8).join("\n"));
    process.exit(cargo.exitCode);
  }
  console.log(`Rust compiler access violation with ${jobs} jobs. Retrying with a smaller job limit.`);
}

const raw = join(target, "wasm32-wasip2", "prototype", "semio_hub_fem_component.wasm");
const descriptor = join(generated, `desc-${run}`);
await mkdir(descriptor);
const described = await logged([describer, "describe", raw, "--out", descriptor], `describe-${run}.log`, root);
if (described.exitCode !== 0) throw Error(described.output.split(/\r?\n/u).slice(-12).join("\n"));
const staged = await logged([process.execPath, join(import.meta.dir, "fem-browser-stage.ts"), "stage", raw, descriptor, stage], `stage-${run}.log`, root);
console.log(staged.output.trim());
process.exit(staged.exitCode);

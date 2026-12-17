import { closeSync, openSync } from "node:fs";
import { mkdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const generated = join(import.meta.dir, "🗑️generated");
const [target, build, temporary] = process.argv.slice(2, 5).map(path => resolve(path));
const selected = new Set(process.argv.slice(5));
if (!target || !build || !temporary) throw Error("Specify the Cargo target, build and temporary directories");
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
await Promise.all([generated, target, build, temporary].map(path => mkdir(path, { recursive: true })));
const cases = [
  ["subspace-storage", "✏️s/🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🎵️subspace/📦️packages/🦀️rust/Cargo.toml", "semio-s-fem-sparse-subspace", "storage"],
  ["subspace-allocation", "✏️s/🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🎵️subspace/📦️packages/🦀️rust/Cargo.toml", "semio-s-fem-sparse-subspace", "allocation_refusal_is_returned_without_panicking"],
  ["2d-mounted-storage", "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.toml", "semio-s-artifact-fem-2d-editor-session", "direct_storage_refusal_falls_back_to_pcg"],
  ["3d-consumer-reuse", "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.toml", "semio-s-artifact-fem-3d-editor-session", "fem3d_retired_consumer_slot_revalidates_unchanged_source_for_new_app"],
] as const;
let failure = false;
for (const [label, manifest, crate, test] of cases) {
  if (selected.size > 0 && !selected.has(label)) continue;
  const log = join(generated, `native-fem-${label}-1216.log`);
  const file = openSync(log, "w");
  try {
    const child = Bun.spawn(["cargo", "test", "--offline", "-j", "4", "--manifest-path", join(root, manifest), "-p", crate, "--lib", "--config", "unstable.build-dir-new-layout=false", test], { cwd: root, env: environment, stdout: file, stderr: file });
    const status = await child.exited;
    const output = await readFile(log, "utf8");
    console.log(label, status, output.split(/\r?\n/u).filter(line => /^test |^error/u.test(line)).slice(-8).join("\n"));
    failure ||= status !== 0 || !/^test result: ok\. [1-9]\d* passed/mu.test(output);
  } finally {
    closeSync(file);
  }
}
process.exitCode = Number(failure);

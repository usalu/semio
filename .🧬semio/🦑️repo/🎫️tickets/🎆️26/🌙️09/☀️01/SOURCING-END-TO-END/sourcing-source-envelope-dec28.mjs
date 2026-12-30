import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { effectiveCargoSourceBoundaryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

const root = resolve(process.argv[2] ?? ".");
const testPackage = process.argv[4];
const subtree = join(root, process.env.SEMIO_ENVELOPE_SUBTREE ?? "✏️s/🔌️plugins/🪵️sourcing");
const output = spawnSync("rg", ["--files", "--hidden", "--glob", "Cargo.toml", subtree], { encoding: "utf8" });
if (output.status !== 0) throw new Error(output.stderr);
const read = async path => {
  try { return await readFile(path); }
  catch (error) { if (error.code === "ENOENT") return null; throw error; }
};
const policy = JSON.parse((await read(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"))).toString()).storage.sourceBoundary;
const analysis = createRustSourceAnalysisV1();
const cfg = testPackage ? ["test", "debug_assertions", "unix", 'target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"', 'target_endian="little"', 'target_pointer_width="64"', 'panic="unwind"']
  : ['target_arch="wasm32"', 'target_os="wasi"', 'target_family="wasm"', 'target_endian="little"', 'target_pointer_width="32"', 'panic="abort"'];
const rows = [];
for (const manifest of output.stdout.trim().split("\n").sort()) {
  const { package: pkg, lib } = Bun.TOML.parse((await read(manifest)).toString());
  if (!pkg || !lib?.path || (testPackage ? pkg.name !== testPackage : /\/🧪️tests\//u.test(manifest))) continue;
  const dir = dirname(manifest);
  const identity = {manifest: relative(root, manifest).split("\\").join("/"), packageName: pkg.name, target: lib.name ?? pkg.name.replaceAll("-", "_"), kind: testPackage ? "test" : lib["proc-macro"] ? "proc-macro" : "library"};
  try {
    const inputs = await readRustSourceClosureV1([resolve(dir, lib.path)], root, cfg, read, { manifestDirectory: dir, generated() {} }, analysis, false);
    const counts = rustSourceCountsV1(inputs);
    const limits = effectiveCargoSourceBoundaryV1(policy, null, identity);
    rows.push({ ...identity, ...counts, limits, exceeds: counts.files > limits.maxSourceFiles || counts.bytes > limits.maxSourceBytes || counts.lines > limits.maxActiveLines });
  } catch (error) {
    rows.push({ ...identity, problem: String(error) });
  }
}
if (testPackage && rows.length !== 1) throw Error(`Expected one declared library for test package ${testPackage}`);
const failures = rows.filter(row => row.problem || row.exceeds);
if (process.argv[3]) {
  await import("node:fs/promises").then(fs => fs.writeFile(process.argv[3], JSON.stringify(rows, null, 2) + "\n"));
  console.log({ checked: rows.length, failures: failures.length, first: failures.slice(0, 3) });
} else process.stdout.write(JSON.stringify(rows, null, 2) + "\n");
if (failures.length) process.exitCode = 1;

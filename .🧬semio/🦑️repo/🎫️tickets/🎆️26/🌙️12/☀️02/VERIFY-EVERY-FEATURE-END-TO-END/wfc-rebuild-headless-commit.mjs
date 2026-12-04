import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const retainedJob = process.argv[2];
assert.ok(retainedJob, "Supply the retained WFC job fingerprint directory");
const job = "semio_s_plugin_wfc_engine_job";
const source = join(root, "✏️s", "🔌️plugins", "🀄️wfc", "⚙️engine", "💼️job");
const entry = join(source, "📦️packages", "🦀️rust", "🦀️.rs");
const changed = Bun.file(join(source, "🧩️job-struct-and-preview", "🦀️.rs"));
const sourceHash = async () => createHash("sha256").update(new Uint8Array(await changed.arrayBuffer())).digest("hex");
const input = await sourceHash();
const fingerprint = await Bun.file(join(retainedJob, "fingerprint", "lib-" + job + ".json")).json();
const replay = (await Bun.file(join(generated, "wfc-2d-headless-coff.rsp")).text()).trim().split(/\r?\n/u);
const trace = await Bun.file(join(generated, "wfc-2d-headless-with-macros.log")).text();
const dependencies = new Map(Array.from(trace.matchAll(/resolving dep `semio_s_plugin_wfc_engine_job`->`([^\x60]+)` [^\n]* extra filename: `-([a-f0-9]+)`/gu),
  match => [match[1], match[2]]));
const prefix = "-Ldependency=";
const pathFlags = replay.filter(line => line.startsWith(prefix));
const paths = [...new Set(pathFlags.map(line => resolve(line.slice(prefix.length))))];
const externs = [];
const used = fingerprint.deps.map(([, name]) => [name, dependencies.get(name)]).filter(([, suffix]) => suffix);
assert.ok(used.some(([name]) => name === "semio_s_plugin_wfc_engine_foundation"));
assert.ok(used.some(([name]) => name === "semio_framework_job"));
for (const [name, suffix] of used) {
  const matches = paths.filter(path => basename(path) === "out" && basename(dirname(path)) === suffix);
  assert.equal(matches.length, 1, "Wrong number of retained output directories for " + name);
  const stem = name + "-" + suffix;
  const files = [join(matches[0], "lib" + stem + ".rlib"), join(matches[0], "lib" + stem + ".rmeta")];
  if (!(await Bun.file(files[0]).exists())) {
    const extension = {win32: ".dll", darwin: ".dylib", linux: ".so"}[process.platform];
    assert.ok(extension);
    files.splice(0, files.length, join(matches[0], (process.platform === "win32" ? "" : "lib") + stem + extension));
  }
  for (const file of files) {
    assert.ok(await Bun.file(file).exists(), "Missing retained dependency " + file);
    externs.push("--extern", name + "=" + file);
  }
}

console.log(JSON.stringify({ retainedDirectCrates: used.length, declaredDirectCrates: fingerprint.deps.length, sourceSha256: input }));
if (process.argv[3] === "--check") process.exit(0);

async function rustc(file, args) {
  const response = join(generated, file);
  await Bun.write(response, args.join("\n") + "\n");
  const process = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "@" + response],
    { stdout: "inherit", stderr: "inherit" });
  assert.equal(await process.exited, 0, "Rust compilation failed for " + file);
}

if (process.argv[3] === "--link-only") {
  assert.equal(input, process.argv[4], "The retained library belongs to a different source");
  for (const extension of ["rlib", "rmeta"]) {
    assert.ok(await Bun.file(join(generated, "lib" + job + "-headless-commit." + extension)).exists());
  }
} else {
  await rustc("wfc-headless-commit-library.rsp", [
    "--edition=2024", "--crate-name", job, "--crate-type=rlib", "--emit=metadata,link",
    "-Zembed-metadata=no", "-Cdebuginfo=0", "-Cmetadata=headless-commit", "-Cextra-filename=-headless-commit",
    "--out-dir", generated, ...pathFlags, ...externs, entry,
  ]);
}
assert.equal(await sourceHash(), input, "The edited WFC source changed during compilation");

const executable = join(generated, "wfc-2d-headless-current" + (process.platform === "win32" ? ".exe" : ""));
const args = replay.filter(line => !line.startsWith("-Lcrate=") || !line.replaceAll("\\", "/").includes("/semio-s-plugin-wfc-engine-job/"));
args[3] = executable;
args.push("-Lcrate=" + generated);
await rustc("wfc-headless-commit-current.rsp", args);
const run = Bun.spawn([executable, join(generated, "wfc-2d-headless-input.json")], { stdout: "inherit", stderr: "inherit" });
assert.equal(await run.exited, 0, "The current WFC engine violated the corridor fixture");
console.log(JSON.stringify({ sourceSha256: input, executable }));

/** 🔍️ Checks the live causal crate against the exact cached dependencies used by the first native release. */
import { dirname, join, resolve } from "node:path";

const ticket = import.meta.dir;
const root = ticket.split("/.🧬semio/")[0]!;
const causal = "🧰️framework/🔨️modules/📡️replication/🔗️causal";
const run = Bun.argv[2] ?? "";
if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(run)) throw new Error("Missing cached native release run ID");
const artifacts = (await Bun.file(join(root, ".cache/f/runs", run, "output.log")).text()).split("\n")
  .filter(line => line.startsWith('{"reason":"compiler-artifact"'))
  .map(line => JSON.parse(line) as { target: { name: string; kind: string[] }; filenames: string[] });
const firstCausal = artifacts.find(entry => entry.target.name === "semio_framework_replication_causal");
const oldMetadata = firstCausal?.filenames.find(path => path.endsWith(".rmeta"));
if (!oldMetadata) throw new Error("The native release cached no causal metadata");
const { dependencies } = await Bun.file(oldMetadata + ".semio-deps").json() as { dependencies: [string, string][] };
const externs = new Map<string, string>();
const search = new Set<string>();
const wanted = new Map(dependencies.map(([name, svh]) => [svh, name.slice(0, name.lastIndexOf("-"))]));
for (const entry of artifacts) for (const path of entry.filenames) {
  if (path.endsWith(".dylib")) {
    if (await Bun.file(path).exists()) search.add(dirname(path));
    continue;
  }
  if (!path.endsWith(".rmeta") || !await Bun.file(path).exists()) continue;
  const manifest = Bun.file(path + ".semio-deps");
  if (!await manifest.exists()) continue;
  const name = wanted.get((await manifest.json() as { svh: string }).svh);
  if (!name || entry.target.name !== name) continue;
  search.add(dirname(path));
  externs.set(name, path);
}
const source = resolve(root, causal, "📦️packages/🦀️rust/🦀️.rs");
const manifest = await Bun.file(join(dirname(source), "Cargo.toml")).text();
const declared = manifest.split("[dependencies]")[1]!.split("[dev-dependencies]")[0]!.split("\n").flatMap(line => /^([\w-]+)(?:\.workspace)?\s*=/u.exec(line)?.[1]?.replaceAll("-", "_") ?? []);
const options = declared.flatMap(name => {
  const path = externs.get(name);
  if (!path) throw new Error("Missing exact cached dependency " + name);
  return ["--extern", name + "=" + path];
});
const metadata = join(ticket, "🗑️generated", "live-causal-replay.rmeta");
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_HOST_CAPACITY: "off", CARGO_PKG_NAME: "semio-framework-replication-causal", CARGO_PKG_VERSION: "0.1.0", CARGO_MANIFEST_DIR: dirname(source) };
const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "+nightly-2026-07-20", "--edition=2021", "--crate-name", "semio_framework_replication_causal", "--crate-type=lib", "--emit=metadata=" + metadata, "-A", "warnings", ...[...search].map(path => "-Ldependency=" + path), ...options, source], { cwd: root, env, stdout: "inherit", stderr: "inherit" });
const status = await compiler.exited;
if (status !== 0 || !await Bun.file(metadata).exists()) throw new Error("Live causal metadata compilation failed with " + status);
console.log("Live causal replay typechecked against", declared.length, "exact cached dependencies");

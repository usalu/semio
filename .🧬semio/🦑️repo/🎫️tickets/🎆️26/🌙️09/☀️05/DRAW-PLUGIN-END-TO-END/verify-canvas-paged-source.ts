/** 🔍️ Links the staged page reader to actual repo-managed PagedBytes. */
import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import { createRequire } from "node:module";

const [lane, compiler, unit = "8521061f396ea96a"] = Bun.argv.slice(2);
assert(/^[pq][a-f0-9]+$/u.test(lane ?? "") && compiler);
const scratch = join(import.meta.dir, "🗑️generated", "canvas-page-proof");
const root = resolve(".cache/b/r/m/u/l", lane, lane.startsWith("q") ? "prototype/build" : "debug/build");
const paths = [...new Bun.Glob("**/out/*.{rmeta,rlib,dylib}").scanSync({cwd: root, absolute: true, onlyFiles: true})];
const choices = paths.filter(path => path.includes("/semio-framework-value/") && path.endsWith(".rlib")).sort();
const value = choices.length === 1 ? choices[0] : choices.find(path => path.includes("/" + unit + "/") && path.endsWith("-" + unit + ".rlib"));
assert(value, "matching native value artifact unavailable: " + JSON.stringify(choices));
const identityPath = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🪪️identity/🦀️.rs";
const identity = (await Bun.file(identityPath).text()).split('#[path="🚦️admission/🦀️.rs"]');
assert.equal(identity.length,2);
await Bun.write(join(scratch,"scene-identity.rs"),identity[0]!);
const fixture = await Bun.file(join(import.meta.dir,"canvas-paged-utf8.json")).json();
const requirePackage = createRequire(import.meta.url);
const iconv = requirePackage("iconv-lite");
for (const {prefix, tail, cuts} of fixture.cases) {
  const full = Buffer.from("a".repeat(prefix) + tail);
  for (let index = 1; index < cuts.length; index++) {
    const bytes = full.subarray(cuts[index-1],cuts[index]);
    assert.deepEqual(iconv.encode(iconv.decode(bytes,"utf8"),"utf8"),bytes);
  }
}
const rows = fixture.cases.map(({prefix,tail,cuts}) => `(${prefix}, ${JSON.stringify(tail)}, &[${cuts.join(", ")}])`);
await Bun.write(join(scratch,"resource-cases.rs"),`const CASES: &[(usize,&str,&[usize])] = &[\n${rows.join(",\n")}\n];\n`);
const proof = await Bun.file(join(import.meta.dir,"canvas-page-proof.rs.txt")).text();
const laneSource = await Bun.file(join(scratch,"owned-lane.rs")).text();
const patch = (await Bun.file(join(import.meta.dir,"editor-raster-source-projection.patch")).text()).split("\n");
const first = patch.findIndex(line => line.startsWith("+ pub fn rebind("));
assert(first >= 0);
const last = patch.findIndex((line, at) => at > first && !line.startsWith("+"));
assert(last > first);
const rebind = patch.slice(first, last).map(line => line.slice(1)).join("\n");
const marker = " pub fn ready(&self)->bool";
assert(laneSource.includes(marker));
const base = laneSource.includes(" pub fn rebind(") ? laneSource : laneSource.replace(marker, rebind + "\n" + marker);
await Bun.write(join(scratch,"lane-with-rebind.rs"),base);
await Bun.write(join(scratch,"proof.rs"),proof.replace('"owned-lane.rs"','"lane-with-rebind.rs"'));
const out = join(scratch,"proof");
const args = [join(scratch,"proof.rs"),"--edition=2024","--test","-Awarnings","-o",out,
  "--extern", "semio_framework_value=" + value.replace(/\.rlib$/u,".rmeta"),
  "--extern", "semio_framework_value=" + value];
for (const dir of new Set(paths.map(dirname))) args.push("-L","dependency=" + dir);
const response = join(scratch,"probe.rsp");
await Bun.write(response,args.join("\n") + "\n");
const build = Bun.spawnSync([compiler, "@" + response],{stdout:"inherit",stderr:"inherit"});
if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
const result = Bun.spawnSync([out],{stdout:"inherit",stderr:"inherit"});
process.exit(result.exitCode ?? 1);

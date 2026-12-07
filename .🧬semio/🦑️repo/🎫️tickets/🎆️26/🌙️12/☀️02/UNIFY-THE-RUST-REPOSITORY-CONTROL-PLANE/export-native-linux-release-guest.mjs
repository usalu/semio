/** 🔍️ Exports the actual guest release, held source manifest and content-matched Cargo receipt. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {constants, copyFileSync, createReadStream, globSync, lstatSync, readFileSync, realpathSync, writeFileSync} from "node:fs";
import {basename, isAbsolute, join, relative} from "node:path";

const [workspace, output] = process.argv.slice(2);
const publication = join(workspace, ".🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo");
const digest = /^[a-f0-9]{64}$/u;
function physical(path, maxBytes) {
 const facts = lstatSync(path);
 assert(facts.isFile() && realpathSync(path) === path && facts.size > 0 && facts.size <= maxBytes, path);
 return facts.size;
}
async function sha256(path, maxBytes) {
 physical(path, maxBytes);
 const hash = createHash("sha256");
 for await (const chunk of createReadStream(path)) hash.update(chunk);
 return hash.digest("hex");
}
const read = (path, maxBytes) => {
 physical(path, maxBytes);
 return JSON.parse(readFileSync(path, "utf8"));
};
const publicReceipt = join(publication, "release-source.json");
const release = read(publicReceipt, 8192);
assert.equal(release.version, 1);
assert(digest.test(release.source) && digest.test(release.observation));
const executable = join(publication, "repo");
assert.equal(release.binary.name, "repo");
assert.equal(physical(executable, 256 * 1024**2), release.binary.bytes);
assert.equal(await sha256(executable, 256 * 1024**2), release.binary.sha256);

const storage = realpathSync(join(workspace, ".cache/b/r"));
const candidates = globSync("**/semio-cargo-provenance/cargo-unit-provenance-*.json", {cwd: storage});
assert(candidates.length > 0 && candidates.length <= 2048);
let observationPath;
for (const candidate of candidates) {
 const path = join(storage, candidate);
 if (await sha256(path, 256 * 1024**2) === release.observation) {
  observationPath = path;
  break;
 }
}
assert(observationPath, "The original Cargo observation must match the release receipt");
const observation = read(observationPath, 256 * 1024**2);
assert.equal(observation.schema, "semio.cargo.provenance-receipt/v1");
assert.equal(observation.status, 0);
assert.equal(observation.cancelled, false);
const cut = observation.cwd;
assert(isAbsolute(cut) && cut === realpathSync(cut) && basename(cut) === release.source.slice(0, 12));
const sourceReceipt = join(cut, ".snapshot.json"), sourceRows = join(cut, ".snapshot.rows");
const snapshot = read(sourceReceipt, 8192);
assert.equal(snapshot.digest, release.source);
assert.equal(snapshot.origin, workspace);
assert.equal(await sha256(sourceRows, 64 * 1024**2), release.source);
const manifest = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml";
assert.equal(relative(cut, observation.manifest), manifest);
const selected = new Map(readFileSync(sourceRows, "utf8").split("\n").map(row => row.split("\t"))
 .filter(([kind, path]) => kind === "f" && [manifest, "Cargo.lock", ".cargo/config.toml", "rust-toolchain.toml"].includes(path))
 .map(([, path, sha]) => [path, sha]));
assert.equal(selected.size, 4);
for (const [path, expected] of [["Cargo.lock", release.lock], [".cargo/config.toml", release.configuration], ["rust-toolchain.toml", release.toolchain]]) {
 assert.equal(selected.get(path), expected);
 const inputs = observation.invocationInputs.filter(([index]) => observation.strings[index] === join(cut, path));
 assert.equal(inputs.length, 1);
 assert.equal(inputs[0][1], expected);
 assert.equal(await sha256(join(cut, path), 8 * 1024**2), expected);
}
assert.equal(await sha256(join(cut, manifest), 256 * 1024), selected.get(manifest));
assert(observation.units.some(unit => unit.artifacts.some(file => file.sha256 === release.binary.sha256)));
const evidence = {source: release.source, cut, manifest, materials: Object.fromEntries(selected), observation: release.observation,
 binary: release.binary.sha256, compilerStatus: observation.status, compilerCancelled: observation.cancelled};
if (output !== undefined) {
 for (const [from, to] of [[executable, "repo"], [publicReceipt, "release-source.json"], [sourceReceipt, "source.json"],
  [sourceRows, "source.rows"], [observationPath, "cargo-observation.json"],
  [join(cut, manifest), "cargo-manifest.toml"], [join(cut, "Cargo.lock"), "cargo-lock.toml"],
  [join(cut, ".cargo/config.toml"), "cargo-config.toml"], [join(cut, "rust-toolchain.toml"), "rust-toolchain.toml"]]) {
  copyFileSync(from, join(output, to), constants.COPYFILE_EXCL);
 }
 writeFileSync(join(output, "observed-verifier.json"), JSON.stringify(evidence) + "\n", {flag: "wx"});
}
console.log("SEMIO_LINUX_PRISTINE_RELEASE_OBSERVED", JSON.stringify(evidence));

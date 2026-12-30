import assert from "node:assert/strict";
import { readFileSync, readdirSync, existsSync, mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { basename, dirname, join, resolve } from "node:path";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const output = join(ticket, "🗑️generated", "sr");
const dependencies = join(output, "deps");
mkdirSync(dependencies, { recursive: true });

const source = join(root, "🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read");
const log = readFileSync(join(ticket, "🗑️generated", "tender-native-site-current-retry.log"), "utf8");
const native = log.split("\n").filter(line => line.startsWith('{"reason":"compiler-artifact"')).map(line => JSON.parse(line));
const crate = "semio_framework_value_snapshot_read";
const artifact = native.find(entry => entry.target.name === crate).filenames.find(file => file.endsWith(".rlib") && existsSync(file));
const build = resolve(dirname(artifact), "../../..");
const metadata = JSON.parse(readFileSync(artifact.replace(/\.rlib$/, ".rmeta.semio-deps"), "utf8"));
const direct = [
  "semio_framework_value", "semio_framework_value_factory",
  "semio_framework_value_snapshot_read_registry", "semio_framework_value_native_owned",
];

const available = new Map();
for (const rel of readdirSync(build, { recursive: true })) {
  const libraryMetadata = rel.endsWith(".rmeta.semio-deps");
  const macroMetadata = rel.endsWith(".dylib.semio-iface");
  if (!libraryMetadata && !macroMetadata) continue;
  const path = join(build, rel);
  const object = libraryMetadata ? path.replace(/\.rmeta\.semio-deps$/, ".rlib") : path.replace(/\.semio-iface$/, "");
  if (!existsSync(object)) continue;
  const identity = basename(object, libraryMetadata ? ".rlib" : ".dylib").slice(3);
  const value = JSON.parse(readFileSync(path, "utf8"));
  available.set(identity + ":" + value.svh, object);
}

function publishedLink(identity, hash) {
  const file = available.get(identity + ":" + hash);
  if (!file) return undefined;
  const link = join(dependencies, basename(file));
  if (!existsSync(link)) symlinkSync(file, link);
  if (!file.endsWith(".rlib")) return link;
  const metadataFile = file.replace(/\.rlib$/, ".rmeta");
  const metadataLink = link.replace(/\.rlib$/, ".rmeta");
  if (!existsSync(metadataLink)) symlinkSync(metadataFile, metadataLink);
  return metadataLink;
}

const externs = [];
for (const [identity, hash] of metadata.dependencies) {
  const link = publishedLink(identity, hash);
  const name = identity.split("-")[0];
  if (!direct.includes(name)) continue;
  assert.ok(link, identity);
  externs.push("--extern", name + "=" + link);
}
assert.equal(externs.length, direct.length * 2);

const rustc = process.env.TENDER_TEST_RUSTC ?? join(homedir(), ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit", timeout: 120000 });
  if (result.error) throw result.error;
  assert.equal(result.status, 0, basename(command));
}
const library = join(output, "lib" + crate + ".rlib");
const shared = ["--edition=2021", "-C", "debuginfo=0", "-L", "dependency=" + dependencies];
run(rustc, [...shared, "--crate-name", crate, "--crate-type=rlib", ...externs, join(source, "🦀️.rs"), "-o", library]);

const serde = native.filter(entry => entry.target.name === "serde_json" && entry.filenames.some(file => file.startsWith(build) && file.endsWith(".rlib"))).at(-1).filenames.find(file => file.endsWith(".rlib"));
const serdeClosure = JSON.parse(readFileSync(serde.replace(/\.rlib$/, ".rmeta.semio-deps"), "utf8"));
for (const [identity, hash] of serdeClosure.dependencies) publishedLink(identity, hash);

const tests = readFileSync(join(source, "👥️duplicate/🧪️tests/🦀️.rs"), "utf8");
const fixture = join(source, "🧪️tests/🧫️fixtures/🔣️.json");
const testBody = tests.replaceAll("../../🧪️tests/🧫️fixtures/🔣️.json", fixture);
const [traceIdentity, traceHash] = metadata.dependencies.find(([name]) => name.startsWith("semio_framework_trace-"));
const trace = publishedLink(traceIdentity, traceHash);
assert.ok(trace);
const testPath = join(output, "check.rs");
const binary = join(output, "check");
writeFileSync(testPath, testBody);
const valueExtern = externs.find(entry => entry.startsWith("semio_framework_value="));
assert.ok(valueExtern);
run(rustc, [...shared, "--test", "--extern", crate + "=" + library, "--extern", valueExtern, "--extern", valueExtern.replace(/\.rmeta$/, ".rlib"), "--extern", "serde_json=" + serde.replace(/\.rlib$/, ".rmeta"), "--extern", "serde_json=" + serde, "--extern", "semio_framework_trace=" + trace, "--extern", "semio_framework_trace=" + trace.replace(/\.rmeta$/, ".rlib"), testPath, "-o", binary]);
run(binary, ["--nocapture"]);

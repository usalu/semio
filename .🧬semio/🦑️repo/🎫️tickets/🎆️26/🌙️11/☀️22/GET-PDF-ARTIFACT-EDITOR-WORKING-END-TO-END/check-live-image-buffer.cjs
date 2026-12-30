const { spawnSync } = require("node:child_process");
const { mkdtempSync, readFileSync, rmSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");

const [imageSource, option] = process.argv.slice(2);
if (!imageSource || (option && option !== "--check")) throw Error("Provide the live PDF image source [--check]");
const live = readFileSync(imageSource, "utf8");
const fragments = live.split("\n").filter(line => line.includes("None=>if let Some(reference)=sampled_artifact_reference"));
if (fragments.length !== 1) throw Error("The live cold image sample branch changed");
const nativeSampleBranch = fragments[0].trim().replace(/^None\s*=>/u, "").replace(/,$/u, "");
const match = live.match(/pub fn admit_packed_samples\([^\n]+\n[^\n]+\n[^\n]+\n\}/u);
if (!match) throw Error("The live packed sample validator changed");

const vectors = JSON.parse(readFileSync(join(__dirname, "image-handoff-vectors.json"), "utf8"));
function octets(value) {
  if (!/^(?:[0-9a-f]{2})+$/u.test(value)) throw Error("Invalid image octets");
  return "[" + Array.from(Buffer.from(value, "hex")).join(",") + "]";
}
const source = readFileSync(join(__dirname, "image-buffer-native-model.rs.in"), "utf8")
  .replace("NATIVE_SAMPLE_BRANCH", () => nativeSampleBranch)
  .replace("NATIVE_SAMPLE_VALIDATION", () => match[0])
  .replace("FIXTURE_IMAGE", () => [vectors.width, vectors.height, vectors.components, vectors.bits].join(","))
  .replace("FIXTURE_RAW", () => octets(vectors.rawHex))
  .replace("FIXTURE_SHORT", () => octets(vectors.invalidHex));
if (option === "--check") {
  console.log("Live image sample branch and portable fixture matched");
  process.exit(0);
}
const work = mkdtempSync(join(__dirname, "🗑️generated", "image-buffer-native-"));
try {
  const path = join(work, "image.rs"), executable = join(work, process.platform === "win32" ? "image.exe" : "image");
  writeFileSync(path, source);
  for (const [command, options] of [
    ["rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", path, "-o", executable]],
    [executable, []],
  ]) {
    const result = spawnSync(command, options, {stdio:"inherit"});
    if (result.status !== 0) throw result.error ?? Error(command + " exited " + (result.signal ?? result.status));
  }
  console.log("Live native sample branch preserved backing, bytes and refusal");
} finally {
  rmSync(work, {recursive:true, force:true});
}

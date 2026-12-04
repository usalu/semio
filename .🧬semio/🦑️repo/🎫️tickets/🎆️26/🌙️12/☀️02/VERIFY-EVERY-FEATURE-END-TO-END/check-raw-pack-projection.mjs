import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const [build, publicationHash, rustc, mode, modelSource] = process.argv.slice(2);
const axisLaw = mode === "axis-law";
const metadataOwners = {
  "owned-metadata": ["semio-framework-value-native-owned", "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/🦀️.rs"],
  "dsl-metadata": ["semio-os-dsl", "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🦀️.rs"],
};
const metadataOwner = metadataOwners[mode];
const publication = metadataOwner?.[0] ?? "semio-os-store-one-item-publication";
const crateName = publication.replaceAll("-", "_");
const production = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs";
const packageRows = await readdir(build);
const out = resolve(import.meta.dir, "🗑️generated", "raw-pack-projection");
await mkdir(out, { recursive: true });

function dependencies(text) {
  return Array.from(text.matchAll(/\[\d+,"([^"]+)",(true|false),(\d+)\]/g), ([, name, macro, hash]) => {
    const bytes = Buffer.alloc(8);
    bytes.writeBigUInt64LE(BigInt(hash));
    return { name, macro: macro === "true", fingerprint: bytes.toString("hex") };
  }).filter(dependency => dependency.name !== "build_script_build");
}
const libraryPaths = new Set();
const located = new Map();

async function locate(dependency) {
  const { fingerprint } = dependency;
  const name = dependency.name === "replication" ? "protocol" : dependency.name.replace(/^semio_framework_os_/,"semio_os_");
  const normalized = { protocol: "semio-framework-replication", pack: "semio-framework-pack", dsl_derive: "semio-os-kernel-dsl-derive" }[name] ?? name.replaceAll("_", "-");
  const candidates = packageRows.filter(row => row === name || row === normalized || row.startsWith(normalized + "@") || row.endsWith("-" + normalized));
  for (const candidate of candidates) {
    const directory = join(build, candidate);
    const entries = await readdir(directory);
    const hits = await Promise.all(entries.map(async entry => {
      const unit = join(directory, entry), stamps = join(unit, "fingerprint"), preferred = "lib-" + name;
      if ((await readFile(join(stamps, preferred), "utf8").catch(() => undefined)) === fingerprint) return { unit, target: name };
      for (const stem of await readdir(stamps).catch(() => [])) {
        if (!stem.startsWith("lib-") || stem.endsWith(".json") || stem === preferred) continue;
        if ((await readFile(join(stamps, stem), "utf8").catch(() => undefined)) === fingerprint) return { unit, target: stem.slice(4) };
      }
      return undefined;
    }));
    const hit = hits.find(Boolean);
    if (!hit) continue;
    const { unit, target } = hit, library = join(unit, "out");
    libraryPaths.add(library);
    const contents = await readdir(library);
    const file = contents.find(row => row.startsWith("lib" + target + "-") && row.endsWith(".rlib")) ??
      contents.find(row => row.startsWith(target + "-") && row.endsWith(".dll")) ??
      contents.find(row => row.startsWith("lib" + target + "-") && row.endsWith(".rmeta"));
    if (!file) throw new Error("Missing compiled library for " + target);
    const metadata = await readFile(join(unit, "fingerprint", "lib-" + target + ".json"), "utf8");
    const matchingMeta = file.replace(/\.rlib$/, ".rmeta");
    const matchingFiles = matchingMeta !== file && contents.includes(matchingMeta) ? [file, matchingMeta] : [file];
    return { artifacts: matchingFiles.map(row => join(library, row)), dependencies: dependencies(metadata) };
  }
  throw new Error("Missing fingerprint " + fingerprint + " for " + name);
}

function select(dependency) {
  const key = dependency.name + ":" + dependency.fingerprint;
  if (!located.has(key)) located.set(key, locate(dependency));
  return located.get(key);
}

const root = await readFile(join(build, publication, publicationHash, "fingerprint", "lib-" + crateName + ".json"), "utf8");
const selected = new Set(["semio_framework_dsl_record", "semio_framework_pack_json", "semio_framework_value", "semio_os_pack"]);
const direct = dependencies(root).filter(row => metadataOwner || selected.has(row.name));
if (!metadataOwner && direct.length !== selected.size) throw new Error("Publication fingerprint lacks the projection dependencies.");
for (let pending = direct; pending.length;) {
  const units = await Promise.all(pending.map(select));
  pending = units.flatMap(unit => unit.dependencies).filter(row => !located.has(row.name + ":" + row.fingerprint));
}
const externs = (await Promise.all(direct.map(async row => (await select(row)).artifacts.map(file => "--extern=" + row.name + "=" + file)))).flat();
if (metadataOwner) {
  const source = resolve(metadataOwner[1]);
  const response = join(out,"" + mode + ".rsp");
  await writeFile(response, ["--edition=2021", "--crate-name", crateName, "--crate-type=lib", "--emit=metadata", source, "-o", join(out,"" + mode + ".rmeta"), ...externs, ...Array.from(libraryPaths, path => "-Ldependency=" + path)].join("\n"));
  const checked = spawnSync(rustc, ["@" + response], { stdio: "inherit" });
  if (checked.status !== 0) throw checked.error ?? new Error("rustc metadata check exited " + checked.status);
  console.log(publication + " compiled to metadata.");
  process.exit(0);
}

const source = join(out, axisLaw ? "axis-law.rs" : "main.rs");
const binary = join(out, axisLaw ? "axis-law.exe" : "pack-projection.exe");
const response = join(out, axisLaw ? "axis-law.rsp" : "rustc.rsp");
if (axisLaw) {
  const axis = await readFile(modelSource, "utf8");
  const projected = axis.match(/^impl semio_framework_pack_json::ArtifactCanonicalJsonTree for FemAxis \{[\s\S]*?^\}/m)?.[0];
  const keys = [...axis.match(/pub enum FemAxis \{([^}]+)\}/u)[1].matchAll(/#\[dsl\(key = "([xyz])"\)\]\s*(?:#\[default\]\s*)?([XYZ]),/gu)];
  const expected = JSON.parse(await readFile(modelSource.replace("/🏗️structure/🦀️.rs", "/📸️snapshot/🔣️.json"), "utf8")).$defs.FemSolid.properties.axis.enum;
  if (!projected || keys.length !== expected.length) throw new Error("Missing authored FEM axis declaration");
  const members = keys.map(([, , rustName]) => rustName).join(", ");
  const cases = keys.map(([, key, rustName]) => "Self::" + rustName + " => " + JSON.stringify(key)).join(", ");
  const values = keys.map(([, , rustName]) => "FemAxis::" + rustName).join(", ");
  await writeFile(source, [
    "use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonTree};",
    "enum FemAxis { " + members + " }",
    "impl FemAxis { fn key(&self) -> &\x27static str { match self { " + cases + " } } }",
    projected,
    "#[test] fn axis_matches_schema() {",
    "for (axis, expected) in [" + values + "].into_iter().zip(" + JSON.stringify(expected) + ") {",
    "let ArtifactCanonicalJsonNode::String(actual) = axis.canonical_tree_node().unwrap() else { panic!(\"axis must project a string\"); };",
    "assert_eq!(actual, expected);",
    "}", "}",
  ].join("\n"));
} else {
  await writeFile(source, "#[path = " + JSON.stringify(resolve(production).replaceAll("\\", "/")) + "]\nmod pack_value;\n#[path = " + JSON.stringify(join(import.meta.dir, "raw-pack-roundtrip-probe.rs").replaceAll("\\", "/")) + "]\nmod roundtrip;\n");
}
await writeFile(response, ["--edition=2021", "--test", "-C", "debuginfo=0", "-C", "link-arg=/DEBUG:NONE", source, "-o", binary, ...externs, ...Array.from(libraryPaths, path => "-Ldependency=" + path)].join("\n"));
const compiled = spawnSync(rustc, ["@" + response], { stdio: "inherit" });
if (compiled.status !== 0) throw compiled.error ?? new Error("rustc exited " + compiled.status);
const tested = spawnSync(binary, [], { stdio: "inherit" });
if (tested.status !== 0) throw tested.error ?? new Error("Projection test exited " + tested.status);

import { readFile, writeFile } from "node:fs/promises";

const retained = "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained";
const packageManifest = "📦️packages/🦀️rust/Cargo.toml";
const edges = [
  { owner: "semio-framework-replication-retained", dependency: "semio-framework-value-native-decoding-loan", manifest: `${retained}/${packageManifest}` },
  { owner: "semio-framework-replication-retained-diagnostic", dependency: "semio-framework-value-paged-text", manifest: `${retained}/⚠️diagnostic/${packageManifest}` },
];
const apply = process.argv.includes("--apply");
const owns = (part: string, name: string) => part.startsWith(`\nname = "${name}"\n`);
for (const { owner, dependency, manifest } of edges) {
  const declared = Bun.TOML.parse(await readFile(manifest, "utf8")) as { dependencies: Record<string, unknown> };
  if (!(dependency in declared.dependencies)) throw new Error(`${owner} no longer declares ${dependency}`);
}

const result = Bun.spawnSync(["rg", "-l", "-F", "-g", "Cargo.lock", ...edges.flatMap(({ owner }) => ["-e", `name = "${owner}"`]), "."]);
if (result.exitCode !== 0) throw new Error("Unable to enumerate the retained crate's locks");
const files = new TextDecoder().decode(result.stdout).trim().split("\n");
let missing = 0;
let updated = 0;
const unresolved: Array<{ path: string; dependency: string }> = [];
for (const path of files) {
  const original = await readFile(path, "utf8");
  const parts = original.split("[[package]]");
  for (const { owner, dependency } of edges) {
    const index = parts.findIndex(part => owns(part, owner));
    if (index === -1) continue;
    const dependencies = parts[index].match(/^dependencies = \[\n([\s\S]*?)^\]/m);
    if (!dependencies) throw new Error(`${path} has no dependency stanza for ${owner}`);
    if (dependencies[1].includes(`"${dependency}"`)) continue;
    if (!parts.some(part => owns(part, dependency))) {
      unresolved.push({ path, dependency });
      continue;
    }

    missing += 1;
    const rows = dependencies[1].trimEnd().split("\n");
    const edge = ` "${dependency}",`;
    const position = rows.findIndex(row => row > edge);
    rows.splice(position === -1 ? rows.length : position, 0, edge);
    parts[index] = parts[index].replace(dependencies[0], `dependencies = [\n${rows.join("\n")}\n]`);
  }
  const next = parts.join("[[package]]");
  if (!apply || next === original) continue;
  if (await readFile(path, "utf8") !== original) throw new Error(`${path} changed during reconciliation`);
  await writeFile(path, next);
  updated += 1;
}
console.log(JSON.stringify({ locks: files.length, missing, updated, unresolved }));
if (unresolved.length) process.exitCode = 1;

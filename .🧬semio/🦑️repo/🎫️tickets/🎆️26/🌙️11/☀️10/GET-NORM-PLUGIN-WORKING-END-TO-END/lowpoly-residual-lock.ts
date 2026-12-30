import { readFileSync, statSync, writeFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

const dracoRoot = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf";
const dracoManifest = `${dracoRoot}/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/📦️packages/🦀️rust/Cargo.toml`;
const sourceSnapshots = [dracoManifest, `${dracoRoot}/Cargo.toml`].map(path => ({ path, text: readFileSync(path, "utf8") }));
const draco = Bun.TOML.parse(sourceSnapshots[0].text) as any;
const gltf = Bun.TOML.parse(sourceSnapshots[1].text) as any;
if (draco.package.name !== "semio-s-artifact-stdio-gltf-draco" || Object.keys(draco.dependencies ?? {}).length) throw Error("Draco package identity or normal dependencies changed");
const newRow = { name: draco.package.name as string, version: gltf.workspace.package.version as string };
const edges: Record<string, { dependency: string; manifest: string }> = {
  "semio-s-artifact-stdio-gltf-model-snapshot": { dependency: newRow.name, manifest: `${dracoRoot}/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml` },
  "semio-framework-dsl-record-receiving-owned": { dependency: "semio-framework-value-native-decoding-loan", manifest: "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️packages/🦀️rust/Cargo.toml" },
  "semio-os-store-engine-bundle": { dependency: "semio-framework-pack", manifest: "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📦️packages/🦀️rust/Cargo.toml" },
  "semio-plugin-testing-caller": { dependency: "semio-ui-contract", manifest: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/Cargo.toml" },
};
for (const [name, edge] of Object.entries(edges)) {
  const text = readFileSync(edge.manifest, "utf8");
  sourceSnapshots.push({ path: edge.manifest, text });
  const manifest = Bun.TOML.parse(text) as any;
  if (manifest.package.name !== name || !manifest.dependencies?.[edge.dependency]) throw Error(`owner manifest no longer proves ${name} → ${edge.dependency}`);
}
const locks = ["✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock", "🌎️hub/Cargo.lock"];
const snapshots = locks.map(path => ({ path, text: readFileSync(path, "utf8"), stat: statSync(path) }));
function externalRows(doc: any): string[] { return doc.package.filter((row: any) => row.source).map((row: any) => JSON.stringify([row.name, row.version, row.source, row.checksum ?? null])); }
function update(snapshot: typeof snapshots[number]): string {
  const before = Bun.TOML.parse(snapshot.text) as any;
  if (before.package.some((row: any) => row.name === newRow.name)) throw Error(`${snapshot.path}: Draco row already exists`);
  const sections = snapshot.text.split(/(?=^\[\[package\]\]\s*$)/m);
  const header = sections.shift()!;
  const parsed = sections.map(section => ({ section, row: (Bun.TOML.parse(section) as any).package[0] }));
  const changed: [string, string][] = [];
  for (const [name, edge] of Object.entries(edges)) {
    const matches = parsed.filter(item => item.row.name === name);
    if (matches.length !== 1) throw Error(`${snapshot.path}: expected one ${name}`);
    const item = matches[0];
    if (item.row.dependencies?.includes(edge.dependency)) continue;
    if (edge.dependency !== newRow.name && before.package.filter((row: any) => row.name === edge.dependency).length !== 1) throw Error(`${snapshot.path}: dependency identity is ambiguous`);
    const updated = item.section.replace(/^dependencies = \[\n([\s\S]*?)^\]/m, (_match, body: string) => {
      const lines = body.split("\n").filter(Boolean), line = ` "${edge.dependency}",`;
      let index = lines.findIndex(existing => existing > line);
      if (index < 0) index = lines.length;
      lines.splice(index, 0, line);
      return `dependencies = [\n${lines.join("\n")}\n]`;
    });
    if (updated === item.section) throw Error(`${snapshot.path}: missing dependency array for ${name}`);
    item.section = updated;
    changed.push([name, edge.dependency]);
  }
  const section = `[[package]]\nname = "${newRow.name}"\nversion = "${newRow.version}"\n\n`;
  let index = parsed.findIndex(item => item.row.name > newRow.name);
  if (index < 0) index = parsed.length;
  parsed.splice(index, 0, { section, row: newRow });
  const output = header + parsed.map(item => item.section).join("");
  const after = Bun.TOML.parse(output) as any;
  const expected = structuredClone(before);
  for (const [name, dependency] of changed) {
    const row = expected.package.find((item: any) => item.name === name);
    row.dependencies = [...row.dependencies, dependency].sort();
  }
  let position = expected.package.findIndex((row: any) => row.name > newRow.name);
  if (position < 0) position = expected.package.length;
  expected.package.splice(position, 0, newRow);
  if (!isDeepStrictEqual(after, expected) || !isDeepStrictEqual(externalRows(before), externalRows(after))) throw Error(`${snapshot.path}: unrelated lock content changed`);
  console.log(`${snapshot.path}: one Draco row, ${changed.length} existing-package edges; ${externalRows(before).length} external tuples unchanged`);
  for (const [name, dependency] of changed) console.log(`  ${name} → ${dependency}`);
  return output;
}
const outputs = snapshots.map(update);
if (process.argv.includes("--apply")) {
  for (const source of sourceSnapshots) if (readFileSync(source.path, "utf8") !== source.text) throw Error(`${source.path}: source manifest changed concurrently; nothing written`);
  for (const snapshot of snapshots) {
    const current = statSync(snapshot.path);
    if (current.mtimeMs !== snapshot.stat.mtimeMs || readFileSync(snapshot.path, "utf8") !== snapshot.text) throw Error(`${snapshot.path}: changed concurrently; nothing written`);
  }
  for (let index = 0; index < snapshots.length; index++) writeFileSync(snapshots[index].path, outputs[index]);
  console.log("Wrote only structurally verified local data.");
}

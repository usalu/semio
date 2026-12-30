/** 🧰️ Registers the existing ISO 16757 editor owners in their Cargo workspace. */
import { readFile, rename, writeFile } from "node:fs/promises";
import { join, posix } from "node:path";

const artifact = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757";
const member = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const packageDirectory = "📦️packages/🦀️rust";
const aliases = new Map([
  ["semio-s-artifact-norm-iso16757-draft-editor", posix.join(member, "✍️draft-editor", packageDirectory)],
  ["semio-s-artifact-norm-iso16757-ifc-transfer", posix.join(member, "📤️ifc-transfer", packageDirectory)],
  ["semio-s-artifact-norm-iso16757-model-catalogue", posix.join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧩️catalogue-model", packageDirectory)],
  ["semio-s-artifact-stdio-step-geometry", posix.join("../../../🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry", packageDirectory)],
  ["semio-s-spatial-kernel-semio-session", posix.join("../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session", packageDirectory)],
]);
type Manifest = {
  package?: { name: string };
  workspace?: { members: string[]; dependencies: Record<string, { path?: string }> };
  dependencies?: Record<string, { workspace?: boolean }>;
  "dev-dependencies"?: Record<string, { workspace?: boolean }>;
};
const toml = (text: string) => Bun.TOML.parse(text) as Manifest;
const read = (file: string) => readFile(file, "utf8");
const manifestPath = join(artifact, "Cargo.toml");
const manifest = await read(manifestPath);
const workspace = toml(manifest).workspace!;
const localOwners = [...aliases.values()].filter(path => !path.startsWith(".."));
for (const [name, path] of aliases) {
  const pkg = toml(await read(join(artifact, path, "Cargo.toml"))).package;
  if (pkg?.name !== name || workspace.dependencies[name] && workspace.dependencies[name]!.path !== path) throw new Error("Ambiguous Cargo owner for " + name);
}
const missingMembers = localOwners.filter(path => !workspace.members.includes(path));
const newAliases = [...aliases].filter(([name]) => !workspace.dependencies[name]);
if (!missingMembers.length && !newAliases.length) {
  console.log("The ISO workspace already registers the active editor owners");
  process.exit(0);
}
const memberAnchor = '    "' + posix.join(member, packageDirectory) + '",\n';
const editorName = "semio-s-artifact-norm-iso16757-editor";
const definitionAnchor = '[workspace.dependencies.' + editorName + ']\npath = "' + posix.join(member, packageDirectory) + '"\n';
if (!manifest.includes(memberAnchor) || !manifest.includes(definitionAnchor)) throw new Error("The ISO workspace owner layout changed");
const next = manifest.replace(memberAnchor, missingMembers.map(path => '    "' + path + '",\n').join("") + memberAnchor)
  .replace(definitionAnchor, definitionAnchor + newAliases.map(([name, path]) => '\n[workspace.dependencies.' + name + ']\npath = "' + path + '"\n').join(""));
const resolved = toml(next).workspace!;
for (const directory of [...localOwners, posix.join(member, packageDirectory)]) {
  const pkg = toml(await read(join(artifact, directory, "Cargo.toml")));
  for (const [name, requirement] of Object.entries({ ...pkg.dependencies, ...pkg["dev-dependencies"] })) {
    if (requirement.workspace && !resolved.dependencies[name]) throw new Error("Unresolved inherited dependency " + name);
  }
}
const staged = join(import.meta.dir, "🗑️generated", "iso16757-cargo-next.toml");
await writeFile(staged, next, { flag: "wx" });
if (await read(manifestPath) !== manifest) throw new Error("Concurrent ISO workspace update detected");
await rename(staged, manifestPath);
console.log("Registered", missingMembers.length, "existing workspace members and", newAliases.length, "resolved dependency aliases");

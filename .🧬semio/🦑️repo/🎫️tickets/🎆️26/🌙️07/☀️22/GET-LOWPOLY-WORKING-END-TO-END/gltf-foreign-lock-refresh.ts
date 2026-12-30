/** 📦️ Stages only the proven normal snapshot→Draco edge and foreign package row. */
import { createHash, randomUUID } from "node:crypto";
import { readdirSync, readFileSync, statSync, writeFileSync, chmodSync, renameSync, unlinkSync, mkdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";

const root = process.cwd();
const ticket = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END");
const generated = join(ticket, "🗑️generated");
const gltf = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf");
const snapshotManifest = join(gltf, "🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml");
const dracoManifest = join(gltf, "🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/📦️packages/🦀️rust/Cargo.toml");
const workspaceManifest = join(gltf, "Cargo.toml");
const snapshotName = "semio-s-artifact-stdio-gltf-model-snapshot";
const dracoName = "semio-s-artifact-stdio-gltf-draco";
const digest = (s: string) => createHash("sha256").update(s).digest("hex");
const parse = (s: string): any => Bun.TOML.parse(s);
const source = [snapshotManifest, dracoManifest, workspaceManifest].map(path => [path, digest(readFileSync(path, "utf8"))] as const);
const owner = parse(readFileSync(dracoManifest, "utf8"));
const snapshot = parse(readFileSync(snapshotManifest, "utf8"));
const workspace = parse(readFileSync(workspaceManifest, "utf8"));
const version = workspace.workspace.package.version;
if (owner.package.name !== dracoName || owner.dependencies && Object.keys(owner.dependencies).length || !snapshot.dependencies?.[dracoName]?.path || typeof version !== "string") throw Error("live Draco normal dependency contract changed");
const row = `[[package]]\nname = "${dracoName}"\nversion = "${version}"\n\n`;
const edge = ` "${dracoName}",\n`;

function lockFiles(directory: string): string[] {
  const result: string[] = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.name.startsWith(".") || ["node_modules", "target", "🗑️generated"].includes(entry.name)) continue;
    const path = join(directory, entry.name);
    if (entry.isDirectory()) { if (!path.includes("💠️lowpoly") && path !== gltf) result.push(...lockFiles(path)); }
    else if (entry.name === "Cargo.lock") result.push(path);
  }
  return result;
}

function transform(before: string): string | undefined {
  const original = parse(before);
  const packages = original.package as any[];
  const parents = packages.filter(p => p.name === snapshotName);
  const existing = packages.filter(p => p.name === dracoName);
  if (parents.length === 0) return undefined;
  if (parents.length !== 1 || existing.length || !Array.isArray(parents[0].dependencies) || parents[0].dependencies.includes(dracoName)) return undefined;
  const sections = before.split(/(?=^\[\[package\]\]$)/mu);
  const names = sections.slice(1).map(block => /^name = "([^"]+)"$/mu.exec(block)?.[1]);
  if (names.some(name => name === undefined) || names.some((name, i) => i > 0 && names[i - 1]! > name!)) throw Error("noncanonical package order");
  const parentIndex = names.indexOf(snapshotName) + 1;
  const marker = ' "semio-s-artifact-stdio-gltf-exports-graphql",\n';
  if (parentIndex === 0 || sections[parentIndex]!.split(marker).length !== 2) throw Error("snapshot dependency anchor changed");
  sections[parentIndex] = sections[parentIndex]!.replace(marker, edge + marker);
  const insertAt = names.findIndex(name => name! > dracoName);
  sections.splice(insertAt < 0 ? sections.length : insertAt + 1, 0, row);
  const after = sections.join("");
  if (after.replace(row, "").replace(edge, "") !== before) throw Error("unrelated lock bytes changed");
  const checked = parse(after);
  const created = checked.package.filter((p: any) => p.name === dracoName);
  if (created.length !== 1 || created[0].version !== version || created[0].dependencies || created[0].source) throw Error("invalid foreign Draco row");
  const copy = structuredClone(checked);
  copy.package = copy.package.filter((p: any) => p.name !== dracoName);
  const changed = copy.package.find((p: any) => p.name === snapshotName);
  changed.dependencies = changed.dependencies.filter((p: string) => p !== dracoName);
  if (JSON.stringify(copy) !== JSON.stringify(original)) throw Error("another package or lock metadata changed");
  return after;
}

mkdirSync(generated, { recursive: true });
const plan: { path: string; before: string; after: string; mode: number; stage: string }[] = [];
for (const path of lockFiles(join(root, "✏️s")).sort()) {
  const before = readFileSync(path, "utf8");let after: string | undefined;
  try { after = transform(before); } catch (error) { console.error("REFUSED", relative(root, path), String(error)); continue; }
  if (after === undefined) continue;
  const stage = join(generated, `gltf-lock-${randomUUID()}.tmp`);
  plan.push({ path, before, after, mode: statSync(path).mode & 0o777, stage });
}
console.log(`planned ${plan.length} foreign consumer locks`);
for (const item of plan) console.log(relative(root, item.path));
if (!process.argv.includes("--apply")) process.exit(0);
for (const item of plan) { writeFileSync(item.stage, item.after, { flag: "wx" });chmodSync(item.stage, item.mode); }
let written = 0, skipped = 0;
for (const item of plan) {
  if (source.some(([path, hash]) => digest(readFileSync(path, "utf8")) !== hash)) throw Error("live owner manifests changed during refresh");
  if (readFileSync(item.path, "utf8") !== item.before) { unlinkSync(item.stage);skipped++;continue; }
  if (statSync(item.stage).dev !== statSync(dirname(item.path)).dev) throw Error("ticket stage and lock are on different filesystems");
  renameSync(item.stage, item.path);written++;
}
console.log(`written ${written}, changed concurrently and skipped ${skipped}`);

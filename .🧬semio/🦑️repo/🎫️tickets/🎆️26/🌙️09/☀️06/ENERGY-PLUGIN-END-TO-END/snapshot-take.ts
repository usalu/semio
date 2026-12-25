/** 🔁️ Seals a new managed checkout snapshot: a clone of a base snapshot plus files or folders of the live tree (a path missing live is removed), with the styling
 * artifacts, the framework workspace members and the lock files republished. The base snapshot stays.
 * usage: repo tools exec --light bun -- <this file> <base-root> [--patches <file with one patch per line>] [--list <file with one repository path per line>] [--from <tree>] [path]...
 * --from takes the listed files from that tree instead of the live one (a path missing there is removed).
 * Patches (paths relative to the list file) apply in order after the live files, to the new snapshot only. */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, statSync, writeFileSync} from "node:fs";
import {basename, dirname, join, relative, resolve} from "node:path";
import {compareUtf8PathsV1, requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {discoverCargoWorkspaces, publishCargoWorkspaceMembership} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const here = import.meta.dirname, repo = resolve(here, "../../../../../../..");
const [base, ...args] = process.argv.slice(2) as [string, ...string[]];
const lines = (file: string): string[] => readFileSync(file, "utf8").split("\n").map(line => line.trim()).filter(line => line && !line.startsWith("#"));
const option = (name: string): string | undefined => {const at = args.indexOf(name); return at < 0 ? undefined : args.splice(at, 2)[1];};
const patchList = option("--patches"), list = option("--list"), source = resolve(option("--from") ?? repo);
const patches = patchList === undefined ? [] : lines(patchList).map(patch => resolve(dirname(patchList), patch));
const listed = [...list === undefined ? [] : lines(list), ...args];
const receipt = JSON.parse(readFileSync(join(base, ".snapshot.json"), "utf8")) as {origin: string; digest: string; files: number; bytes: number};
await requireCheckoutSnapshotRootV1(base, receipt.origin);
const root = join(dirname(base), ".take-" + process.pid);
if (spawnSync("cp", [process.platform === "darwin" ? "-Rc" : "-a", base, root], {stdio: "inherit"}).status !== 0) throw Error("base snapshot could not be cloned");
const rows = new Map(readFileSync(join(root, ".snapshot.rows"), "utf8").split("\n").filter(Boolean).map(line => [line.split("\t")[1]!, line]));
const changed = new Set<string>();
const files = (base: string, folder: string): string[] => !existsSync(join(base, folder)) ? [] : readdirSync(join(base, folder), {withFileTypes: true}).flatMap(entry =>
  ["node_modules", "target", ".DS_Store"].includes(entry.name) ? [] : entry.isDirectory() ? files(base, folder + "/" + entry.name) : [folder + "/" + entry.name]);
const put = (path: string, data: Buffer): void => {
  const target = join(root, path);
  mkdirSync(dirname(target), {recursive: true});
  rmSync(target, {force: true});
  writeFileSync(target, data);
  chmodSync(target, 0o644);
  changed.add(path);
};
for (const folder of listed) {
  if (!existsSync(join(source, folder)) && !existsSync(join(root, folder))) throw Error("neither in the source tree nor in the base snapshot: " + folder);
  if (existsSync(join(source, folder)) && statSync(join(source, folder)).isFile()) {
    if (!existsSync(join(root, folder)) || !readFileSync(join(source, folder)).equals(readFileSync(join(root, folder)))) put(folder, readFileSync(join(source, folder)));
    continue;
  }
  if (existsSync(join(root, folder)) && statSync(join(root, folder)).isFile()) {rmSync(join(root, folder), {force: true}); changed.add(folder); continue;}
  const live = new Set(files(source, folder));
  for (const path of files(root, folder)) if (!live.has(path)) {rmSync(join(root, path), {force: true}); changed.add(path);}
  for (const path of live) {
    const data = readFileSync(join(source, path));
    if (!existsSync(join(root, path)) || !data.equals(readFileSync(join(root, path)))) put(path, data);
  }
}
for (const patch of patches) {
  if (!existsSync(patch)) throw Error("missing patch " + patch);
  const targets = [...new Set([...readFileSync(patch, "utf8").matchAll(/^(?:---|\+\+\+) [ab]\/([^\t\n]+)/gmu)].map(match => match[1]!.trimEnd()))];
  for (const path of targets) if (existsSync(join(root, path))) put(path, readFileSync(join(root, path)));
  const run = (extra: string[]) => spawnSync("patch", ["-p1", "-F0", "-f", "--no-backup-if-mismatch", "-d", root, "-i", patch, ...extra], {encoding: "utf8"});
  const check = run(["--dry-run"]);
  if (check.status !== 0) {rmSync(root, {recursive: true, force: true}); throw Error("patch does not apply: " + patch + "\n" + check.stdout + check.stderr);}
  const applied = run([]);
  if (applied.status !== 0) throw Error("patch failed: " + patch + "\n" + applied.stdout + applied.stderr);
  for (const path of targets) changed.add(path);
  const added = (target: string): string => readFileSync(patch, "utf8").split(/^(?=--- )/mu).filter(part => part.split("\n")[1]?.includes(target))
    .flatMap(part => part.split("\n").slice(2).filter(line => /^[+-]/u.test(line))).join("\n");
  const bindings = added("🤖️generated/🪪️manifest/🟦️.ts");
  if (bindings && bindings !== added("📽️projection/📖️rows-t-z/🦀️.rs")) throw Error("generated manifest bindings differ from their projection source in " + patch);
  console.log(`[take] applied ${basename(patch)}: ${targets.length} files${bindings ? ", generated bindings match the projection rows" : ""}`);
}
const styling = await import(join(root, "🧰️framework/🔨️modules/🖱️ui/🎨️styling/📽️projection/🟦️.ts")) as {renderStylingArtifacts(): readonly {path: string; content: string}[]};
for (const artifact of styling.renderStylingArtifacts()) {
  const path = relative(realpathSync(root), artifact.path);
  if (path.startsWith("..")) throw Error("styling artifact outside the snapshot: " + artifact.path);
  if (!existsSync(artifact.path) || readFileSync(artifact.path, "utf8") !== artifact.content) {put(path, Buffer.from(artifact.content)); console.log("[take] regenerated", path);}
}
const framework = "🧰️framework/Cargo.toml";
put(framework, readFileSync(join(root, framework)));
publishCargoWorkspaceMembership(root, discoverCargoWorkspaces(root).find(owner => owner.manifest === framework)!, "write");
for (const workspace of ["", "🌎️hub", "🧰️framework"]) {
  const patch = join(root, "..", "take.patch"), lock = join(workspace, "Cargo.lock");
  const made = spawnSync("python3", ["-I", join(here, "workspace-lock.py"), root, patch, workspace], {encoding: "utf8"});
  console.log(`[take] ${lock}: ${made.stdout.trim().split("\n").join(" | ").slice(0, 300)}`);
  if (made.status !== 0 || !/problems \[\]\s*\ndangling \[\]/u.test(made.stdout)) throw Error(lock + " is not clean: " + made.stdout + made.stderr);
  if (readFileSync(patch, "utf8").trim()) {
    put(lock, readFileSync(join(root, lock)));
    if (spawnSync("patch", ["-s", "-p1", "-F0", "--no-backup-if-mismatch", "-d", root, "-i", patch], {stdio: "inherit"}).status !== 0) throw Error(lock + " patch did not apply");
  }
  rmSync(patch, {force: true});
}
for (const path of changed) {
  const target = join(root, path), old = rows.get(path);
  if (old) {receipt.files--;}
  if (!existsSync(target)) {rows.delete(path); continue;}
  const data = readFileSync(target);
  chmodSync(target, 0o444);
  rows.set(path, ["f", path, createHash("sha256").update(data).digest("hex"), "-"].join("\t"));
  receipt.files++;
}
const ledger = [...rows.keys()].sort(compareUtf8PathsV1).map(path => rows.get(path) + "\n").join("");
receipt.digest = createHash("sha256").update(ledger).digest("hex");
const sealed = join(dirname(root), receipt.digest.slice(0, 12));
for (const [name, text] of [[".snapshot.rows", ledger], [".snapshot.json", JSON.stringify(receipt) + "\n"]] as const) {
  chmodSync(join(root, name), 0o644);
  writeFileSync(join(root, name), text);
}
if (existsSync(sealed)) rmSync(root, {recursive: true, force: true});
else renameSync(root, sealed);
await requireCheckoutSnapshotRootV1(sealed, receipt.origin);
console.log(`[take] changed ${changed.size}, root ${sealed} digest ${receipt.digest}`);

/** 🧊️ Captures a managed checkout snapshot of the live tree that holds exactly the content of a kept attempt-70 checkout (~/.frz/w, a clone of
 * snapshot d56a0bc787ee), adds what only that checkout has, drops what only the live tree has, and re-seals ledger, receipt and name.
 * usage: [KEPT=<checkout or snapshot with that content>] [LIVE=<list of fixed files>] repo tools exec --light bun -- <this file> */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync, lstatSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname, join, resolve} from "node:path";
import {captureCheckoutSnapshotV1, compareUtf8PathsV1, requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const here = import.meta.dirname, repo = resolve(here, "../../../../../../.."), kept = process.env.KEPT ?? join(homedir(), ".frz/w"), patched = lstatSync(join(kept, ".snapshot.json"), {throwIfNoEntry: false}) !== undefined;
if (!lstatSync(join(kept, "Cargo.lock"), {throwIfNoEntry: false})) throw Error("kept checkout is missing: " + kept);
const standIns = new Set(["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts", "🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts"]);
/** 🧱️ Taken from the live tree as they are: the IFC catalogs that decode their committed pack instead of generated table crates. */
const catalog = /🗿️artifacts\/🏗️ifc\/🏅️standards\/.*\/🧬️schema\/📚️catalog\/(data\.rs|catalog\.ifcpack|📦️packages\/🦀️rust\/Cargo\.toml)$/u;
/** 🩹️ Our own fixes, one path per line in the file LIVE names: taken from the live tree as they are. */
const fixes = new Set(process.env.LIVE ? readFileSync(process.env.LIVE, "utf8").split("\n").filter(Boolean) : []);
const skipped = new Set(["node_modules", ".cache", ".git", ".🧬semio", ".standalone", "🗑️generated", "target", ".nx", ".venv"]);
const file = (path: string): boolean => lstatSync(path, {throwIfNoEntry: false})?.isFile() === true;
const extra: string[] = [], tops = new Set<string>(), seen = new Set<string>();

const replace = (target: string, data: Buffer): void => {
  const mode = lstatSync(target).mode;
  rmSync(target, {force: true});
  writeFileSync(target, data);
  chmodSync(target, mode & 0o777);
};

const snapshot = await captureCheckoutSnapshotV1({
  workspace: repo,
  signal: new AbortController().signal,
  onEvent: text => console.log("[snapshot] " + text),
  settle: async ({stage, files}) => {
    const written = new Set<string>();
    for (const path of files) {
      const target = join(stage, path), source = join(kept, path);
      tops.add(path.split("/")[0]!);
      seen.add(path);
      if (!file(target) || catalog.test(path) || fixes.has(path)) continue;
      if (!file(source)) {extra.push(path); continue;}
      const data = readFileSync(source);
      if (!data.equals(readFileSync(target))) {replace(target, data); written.add(path);}
    }
    if (!patched && spawnSync("patch", ["-s", join(stage, "Cargo.lock"), join(here, "attempt70-root-lock.patch")], {stdio: "inherit"}).status !== 0) throw Error("root lock correction did not apply");
    if (!patched) written.add("Cargo.lock");
    const locks = ["🌎️hub", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model", "✏️s", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"].map(folder => folder + "/Cargo.lock");
    if (spawnSync("python3", ["-I", join(here, "dropcat.py"), stage], {stdio: "inherit"}).status !== 0) throw Error("catalog lock changes did not apply");
    for (const lock of locks) written.add(lock);
    console.log(`[capture] set ${written.size} files back, ${extra.length} only in the live tree`);
    return [...written];
  },
});

const root = snapshot.root, receipt = JSON.parse(readFileSync(join(root, ".snapshot.json"), "utf8")) as {origin: string; digest: string; files: number; bytes: number};
let rows = readFileSync(join(root, ".snapshot.rows"), "utf8").split("\n").filter(Boolean).map(line => ({path: line.split("\t")[1]!, line}));
const dropped = new Set(extra.filter(path => /\.(rs|toml|lock)$/u.test(path)));
for (const path of dropped) {
  receipt.bytes -= lstatSync(join(root, path)).size;
  receipt.files--;
  rmSync(join(root, path), {force: true});
}
rows = rows.filter(row => !dropped.has(row.path));
const added: string[] = [];
const walk = (folder: string): void => {
  for (const entry of readdirSync(join(kept, folder), {withFileTypes: true})) {
    const path = folder ? folder + "/" + entry.name : entry.name;
    if (skipped.has(entry.name) || !folder && !tops.has(entry.name)) continue;
    if (entry.isDirectory()) walk(path);
    else if (entry.isFile() && !seen.has(path) && !standIns.has(path) && entry.name !== ".DS_Store") added.push(path);
  }
};
walk("");
for (const path of added) {
  const data = readFileSync(join(kept, path)), target = join(root, path);
  mkdirSync(dirname(target), {recursive: true});
  writeFileSync(target, data);
  chmodSync(target, 0o444);
  rows.push({path, line: ["f", path, createHash("sha256").update(data).digest("hex"), "-"].join("\t")});
  receipt.files++;
  receipt.bytes += data.length;
}
const ledger = rows.sort((left, right) => compareUtf8PathsV1(left.path, right.path)).map(row => row.line + "\n").join("");
receipt.digest = createHash("sha256").update(ledger).digest("hex");
const sealed = join(dirname(root), receipt.digest.slice(0, 12));
chmodSync(join(root, ".snapshot.rows"), 0o644);
writeFileSync(join(root, ".snapshot.rows"), ledger);
chmodSync(join(root, ".snapshot.json"), 0o644);
writeFileSync(join(root, ".snapshot.json"), JSON.stringify(receipt) + "\n");
renameSync(root, sealed);
await requireCheckoutSnapshotRootV1(sealed, receipt.origin);
console.log(`[capture] dropped ${dropped.size}, added ${added.length}`);
for (const path of added.slice(0, 40)) console.log("[capture] added " + path);
console.log("[capture] root " + sealed);

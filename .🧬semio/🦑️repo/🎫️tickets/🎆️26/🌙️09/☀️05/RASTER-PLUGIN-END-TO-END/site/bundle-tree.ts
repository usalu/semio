/** 🌳️ Completes the frozen bundle tree beside the live one: no link leads back into live, staged artifacts are clones, the release fixes are applied.
 * Run from the live workspace root: repo tools exec --light bun -- <this file> <tree> [snapshot]
 * With a snapshot, the tree starts as its clone and only files the snapshot lacks come from live. The staged artifacts follow in the chain, after its catalog and session stages have mounted the tree's cache images. */
import { cpSync, existsSync, lstatSync, mkdirSync, readdirSync, readlinkSync, symlinkSync, unlinkSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const live = process.cwd(), tree = resolve(process.argv[2]!);
if (tree === live || tree.startsWith(live + "/")) throw new Error("The bundle tree must lie outside the live workspace");
const clone = (path: string, from = join(live, path)) => {
  if (!existsSync(from)) return;
  mkdirSync(dirname(join(tree, path)), { recursive: true });
  const run = Bun.spawnSync(["cp", "-c", "-R", lstatSync(from).isDirectory() ? `${from}/.` : from, join(tree, path)]);
  if (run.exitCode !== 0) throw new Error(`clone ${path}: ${run.stderr.toString().slice(0, 300)}`);
  Bun.spawnSync(["chmod", "-R", "u+w", join(tree, path)]);
};

const source = process.argv[3] && resolve(process.argv[3]);
if (source) {
  clone("", source);
  for (const folder of ["🧰️framework", "✏️s", "🌎️hub", "♻️mit-bestand"]) Bun.spawnSync(["cp", "-c", "-R", "-n", `${join(live, folder)}/.`, join(tree, folder)]);
  for (const name of readdirSync(live)) if (!existsSync(join(tree, name)) && !["node_modules", "target", ".git", ".cache", ".🧬semio", "🗑️generated", "w", "Users"].includes(name)) clone(name);
}

const stores = new Set<string>();
let moved = 0;
const relink = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) relink(path);
    else if (entry.isSymbolicLink()) {
      const target = readlinkSync(path);
      /** 🔗️ A link may lead back into live or into the copy the tree was cloned from. */
      const origin = [live, ...(source ? [source] : [])].find((root) => target.startsWith(root + "/"));
      if (origin === undefined) continue;
      const inside = target.slice(origin.length + 1);
      if (inside.startsWith(".cache/b/d/") && !stores.has(inside)) {
        stores.add(inside);
        if (!existsSync(join(tree, inside))) clone(inside);
        else Bun.spawnSync(["chmod", "-R", "u+w", join(tree, inside)]);
        if (lstatSync(join(tree, inside)).isDirectory()) relink(join(tree, inside));
      }
      unlinkSync(path);
      symlinkSync(join(tree, inside), path);
      moved++;
    }
  }
};

/** 📚️ Refills a package store an interrupted run left partial; files already there, relinked ones included, are kept. */
const refill = (path: string) => {
  Bun.spawnSync(["chmod", "-R", "u+w", join(tree, path)]);
  Bun.spawnSync(["cp", "-c", "-R", "-n", `${join(live, path)}/.`, join(tree, path)]);
  Bun.spawnSync(["chmod", "-R", "u+w", join(tree, path)]);
};
const storeRoot = ".cache/b/d/m/j";
for (const id of existsSync(join(tree, storeRoot)) ? readdirSync(join(tree, storeRoot)) : []) refill(`${storeRoot}/${id}`);
const ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END";
clone(`${ticket}/site`);
for (const name of readdirSync(join(live, ticket)).filter((name) => /\.(?:ts|json)$/u.test(name))) clone(`${ticket}/${name}`);
mkdirSync(join(tree, ticket, "🗑️generated"), { recursive: true });
relink(tree);
console.log(`links moved into the tree: ${moved}; package stores cloned: ${stores.size}`);

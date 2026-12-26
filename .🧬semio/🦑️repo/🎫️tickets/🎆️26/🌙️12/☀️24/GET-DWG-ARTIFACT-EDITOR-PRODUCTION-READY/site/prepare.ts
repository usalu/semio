/** 🧷️ Makes the frozen copy able to build the site without any install: its own `node_modules` links (workspace packages into the copy, third party into the finished build), and the finished engines, fonts, canvas assets and native transpiler copied over. Only reads the finished build, never deletes: what it replaces is moved into `<copy>/.replaced`. `repo <this file> <copy> <finished build>` */
import { existsSync, lstatSync, mkdirSync, readdirSync, readlinkSync, realpathSync, renameSync, symlinkSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";

const [copy, donor] = process.argv.slice(2).map((path) => resolve(path));
if (!copy || !donor) throw Error("usage: prepare.ts <copy> <finished build>");
if (realpathSync(copy) !== "/private/tmp/dwg-src") throw Error("only the DWG copy may be changed");

const owned = (path: string) => { if (existsSync(dirname(path)) && !(realpathSync(dirname(path)) + sep).startsWith(copy + sep)) throw Error(`outside the copy: ${path}`); return path; };
const aside = join(copy, ".replaced", String(Date.now()));
const retire = (path: string) => {
  if (!lstatSync(owned(path), { throwIfNoEntry: false })) return;
  const to = join(aside, path.slice(copy.length + 1).replaceAll(sep, "~"));
  mkdirSync(aside, { recursive: true });
  renameSync(path, to);
};
const roots = [...new Bun.Glob("**/node_modules").scanSync({ cwd: donor, onlyFiles: false, followSymlinks: false, dot: false })].filter((path) => path.split("/").filter((part) => part === "node_modules").length === 1);
let links = 0;

function link(source: string, target: string, scoped: boolean): void {
  const facts = lstatSync(source);
  if (scoped && facts.isDirectory()) { mkdirSync(owned(target), { recursive: true }); for (const name of readdirSync(source)) link(join(source, name), join(target, name), false); return; }
  let to = source;
  if (facts.isSymbolicLink()) {
    const raw = readlinkSync(source), absolute = resolve(realpathSync(dirname(source)), raw);
    to = absolute.startsWith(donor + sep) && !absolute.includes(`${sep}.cache${sep}`) && !absolute.includes(`${sep}node_modules${sep}`) ? copy + absolute.slice(donor.length) : raw.startsWith(".") && dirname(source).endsWith(`${sep}.bin`) ? raw : absolute;
  }
  symlinkSync(to, owned(target)); links++;
}

for (const relative of new Set(["node_modules", ...roots])) {
  const source = join(donor, relative), target = join(copy, relative);
  if (!existsSync(source) || !existsSync(dirname(target))) continue;
  retire(target);
  mkdirSync(target);
  for (const name of readdirSync(source)) {
    if (name.startsWith(".vite") || name === ".cache") continue;
    link(join(source, name), join(target, name), name.startsWith("@") || name === ".bin");
  }
}
console.log(`node_modules: ${links} links`);

const products = ".cache/b/p/m";
for (const part of ["browser/release/wasm-packages", "browser/release/tools/native-transpile", "infinite/release", "canvas/release"]) {
  const source = join(donor, products, part), target = join(copy, products, part);
  if (!existsSync(source)) throw Error(`the finished build lacks ${part}`);
  retire(target);
  mkdirSync(dirname(target), { recursive: true });
  if (Bun.spawnSync(["cp", "-c", "-R", source, target]).exitCode !== 0) throw Error(`copy failed: ${part}`);
  console.log(`copied ${part}`);
}

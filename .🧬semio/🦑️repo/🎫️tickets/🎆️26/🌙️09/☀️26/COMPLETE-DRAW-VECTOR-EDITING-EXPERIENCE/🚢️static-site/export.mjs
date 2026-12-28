/** 📤️ Copies a finished distribution into the Pages working folder: keeps `CNAME`, `README.md` and `.git`, adds `.nojekyll`, and keeps the previous generation's hashed files so open tabs still load. Never commits. */
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

const dry = process.argv.includes("--dry-run");
const [source, target] = process.argv.slice(2).filter(value => value !== "--dry-run").map(path => resolve(path));
if (!source || !target) throw Error("usage: export.mjs <distribution> <pages-folder> [--dry-run]");
if (!existsSync(join(source, "index.html"))) throw Error("The distribution has no index.html");
if (!existsSync(join(target, "CNAME"))) throw Error("The target has no CNAME");
const kept = new Set(["CNAME", "README.md"]), record = join(target, ".semio-export.json");
const list = (root, directory = root) => readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.name === ".git" || entry.name === ".DS_Store" ? [] : entry.isDirectory() ? list(root, join(directory, entry.name)) : [relative(root, join(directory, entry.name)).split(sep).join("/")]);
const previous = existsSync(record) ? JSON.parse(readFileSync(record, "utf8")) : { current: [], retained: [] };
const current = list(source).filter(file => !kept.has(file) && !file.endsWith(".map")).sort();
const fresh = new Set(current), retained = previous.current.filter(file => !fresh.has(file) && /-[A-Za-z0-9_-]{8,}(\.[a-z0-9]+)+$/.test(file));
const owned = new Set([...current, ...retained]);
const foreign = list(target).filter(file => !kept.has(file) && !previous.current.includes(file) && !previous.retained.includes(file) && !fresh.has(file) && file !== ".nojekyll" && file !== ".semio-export.json");
if (foreign.length) throw Error(`The target holds ${foreign.length} files this export did not write, for example ${foreign[0]}`);
if (dry) {
  const before = new Set(list(target)), removed = [...previous.current, ...previous.retained].filter(file => !owned.has(file) && before.has(file));
  console.log(`[export] dry run: ${current.filter(file => !before.has(file)).length} files new, ${current.filter(file => before.has(file)).length} replaced, ${removed.length} removed, ${retained.length} of the previous generation kept, ${current.reduce((sum, file) => sum + statSync(join(source, file)).size, 0)} bytes; kept as they are: CNAME, README.md, .git`);
  process.exit(0);
}
for (const file of current) {
  mkdirSync(dirname(join(target, file)), { recursive: true });
  copyFileSync(join(source, file), join(target, file));
}
for (const file of [...previous.current, ...previous.retained]) if (!owned.has(file)) rmSync(join(target, file), { force: true });
const prune = directory => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) if (entry.isDirectory() && entry.name !== ".git") prune(join(directory, entry.name));
  if (directory !== target && !readdirSync(directory).length) rmSync(directory, { recursive: true });
};
prune(target);
writeFileSync(join(target, ".nojekyll"), "");
writeFileSync(record, `${JSON.stringify({ current, retained }, null, 2)}\n`);
console.log(`[export] ${current.length} files written, ${retained.length} of the previous generation kept, ${current.reduce((sum, file) => sum + statSync(join(target, file)).size, 0)} bytes`);

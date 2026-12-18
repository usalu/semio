import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile, lstat, mkdir, readFile } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";

const root = resolve(process.cwd());
const sweep = join(root, ".cache", "f", "lost", "1797503423511-sweep");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const uploader = "⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader";
const entries = [
  `${uploader}/🔒️ownership/🟦️.ts`,
  `${uploader}/🔒️ownership/🧬️schema/🔣️.json`,
  `${uploader}/🛡️image/🟦️.ts`,
  `${uploader}/🛡️image/🧬️schema/🔣️.json`,
  "🏗️build/🌡️host-capacity/📦️dependency-turn/🟦️.ts",
  "🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧩️segments/🧬️schema/🔣️.json",
];
const digest = async (path: string) => createHash("sha256").update(await readFile(path)).digest("hex");
for (const path of entries) {
  const destination = join(root, library, path), source = join(sweep, library, path);
  const lost = await lstat(source).catch(error => { if (error.code !== "ENOENT") throw error; });
  if (!lost) { console.log(JSON.stringify({ path, state: "missing-witness" })); continue; }
  if (!lost.isFile() || lost.nlink !== 1 || lost.size > 256 * 1024) throw Error(`Invalid preserved file: ${path}`);
  const expected = await digest(source);
  const target = await lstat(destination).catch(error => { if (error.code !== "ENOENT") throw error; });
  if (target) { console.log(JSON.stringify({ path, state: "retained-live", same: target.isFile() && await digest(destination) === expected })); continue; }
  if (process.argv[2] !== "--restore") { console.log(JSON.stringify({ path, state: "eligible", sha256: expected })); continue; }
  let directory = root;
  for (const component of relative(root, dirname(destination)).split(sep)) {
    directory = join(directory, component);
    try { await mkdir(directory); } catch (error) { if (error.code !== "EEXIST") throw error; }
    if (!(await lstat(directory)).isDirectory()) throw Error(`Destination ancestor is not a real directory: ${directory}`);
  }
  try { await copyFile(source, destination, constants.COPYFILE_EXCL); }
  catch (error) { if (error.code !== "EEXIST") throw error; console.log(JSON.stringify({ path, state: "peer-restored" })); continue; }
  if (await digest(destination) !== expected) throw Error(`Restored bytes changed: ${path}`);
  console.log(JSON.stringify({ path, state: "restored", sha256: expected }));
}

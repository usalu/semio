/** 🪞️ Turns byte-identical files of one folder into APFS clones of each other, without links and without leaving the folder:
 * <bun> <this file> <folder>. Copies made across volumes are full copies; this gives their blocks back. */
import { createHash } from "node:crypto";
import { chmodSync, constants, copyFileSync, lstatSync, readdirSync, readFileSync, renameSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2]!);
const free = () => { const volume = statfsSync(root); return Math.round((volume.bavail * volume.bsize) / 1024 ** 3 * 10) / 10; };
const masters = new Map<string, string>();
let files = 0, cloned = 0, bytes = 0;
const before = free();
const walk = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) { walk(path); continue; }
    if (!entry.isFile()) continue;
    const info = lstatSync(path);
    if (info.size === 0) continue;
    files++;
    const key = `${info.size}:${createHash("sha1").update(readFileSync(path)).digest("base64")}`, master = masters.get(key);
    if (master === undefined) { masters.set(key, path); continue; }
    const next = `${path}.clone`;
    copyFileSync(master, next, constants.COPYFILE_FICLONE_FORCE);
    chmodSync(next, info.mode & 0o777);
    renameSync(next, path);
    cloned++;
    bytes += info.size;
    if (cloned % 20000 === 0) console.log(`${cloned} cloned, ${free()} GiB free`);
  }
};
walk(root);
console.log(`${files} files, ${cloned} turned into clones (${Math.round(bytes / 1024 ** 2)} MB of duplicate content); free ${before} -> ${free()} GiB`);

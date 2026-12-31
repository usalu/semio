import { constants } from "node:fs";
import { copyFile, lstat, mkdir, readFile, readdir, statfs, unlink } from "node:fs/promises";
import { join, resolve } from "node:path";

const [compilerRoot, backup] = process.argv.slice(2).map(value => resolve(value));
if (!compilerRoot || !backup || backup.startsWith(compilerRoot + "/")) throw Error("Separate compiler and backup roots required");
const cutoff = Date.now() - 24 * 60 * 60 * 1000;
const goal = 4 * 2 ** 30 + 64 * 2 ** 20;
const available = async () => {
  const stat = await statfs(compilerRoot);
  return stat.bavail * stat.bsize;
};
const inode = (stat: Awaited<ReturnType<typeof lstat>>) => [stat.dev, stat.ino, stat.nlink, stat.size, stat.mtimeMs, stat.ctimeMs].join(":");
const moved: string[] = [];
const initial = await available();
for (const [mode, profile] of [["prototype", "p"], ["release", "r"]]) {
  const captures = join(compilerRoot, "cargo", mode, "captures");
  const ledger = join(compilerRoot, "b", profile, "semio-cargo-provenance");
  const destination = join(backup, mode);
  for (const root of [captures, ledger]) {
    const stat = await lstat(root);
    if (!stat.isDirectory() || stat.isSymbolicLink()) throw Error("Physical capture and ledger directories required");
  }
  await mkdir(destination, { recursive: true });
  for (const name of (await readdir(captures)).sort()) {
    if (await available() >= goal) break;
    if (!/^cargo-unit-provenance-[A-Za-z0-9._-]{1,200}\.json$/u.test(name)) continue;
    const source = join(captures, name), canonical = join(ledger, name), saved = join(destination, name);
    const before = await lstat(source);
    if (!before.isFile() || before.nlink !== 1 || before.mtimeMs >= cutoff || before.size > 128 * 2 ** 20) continue;
    const ledgerBefore = await lstat(canonical).catch(error => {
      if (error.code !== "ENOENT") throw error;
      return undefined;
    });
    if (!ledgerBefore?.isFile() || ledgerBefore.size !== before.size) continue;
    const sourceBytes = await readFile(source);
    if (!sourceBytes.equals(await readFile(canonical))) continue;
    await copyFile(source, saved, constants.COPYFILE_EXCL);
    if (!sourceBytes.equals(await readFile(saved))) throw Error(`Backup mismatch for ${name}`);
    if (inode(await lstat(source)) !== inode(before) || inode(await lstat(canonical)) !== inode(ledgerBefore) ||
        !sourceBytes.equals(await readFile(canonical))) throw Error(`Compiler receipt changed during backup for ${name}`);
    await unlink(source);
    moved.push(join(mode, name));
  }
}
console.log(JSON.stringify({ initial, final: await available(), backedUp: moved, backup }));

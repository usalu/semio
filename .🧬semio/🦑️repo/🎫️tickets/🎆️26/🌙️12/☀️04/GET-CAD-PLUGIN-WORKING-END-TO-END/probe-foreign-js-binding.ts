import { lstat, open, opendir, readlink } from "node:fs/promises";
import { join, resolve } from "node:path";

for (const root of [process.cwd(), ...process.argv.slice(2).map(path => resolve(path))]) {
  const packageRoot = join(root, "♻️mit-bestand");
  const path = join(packageRoot, "node_modules");
  try {
    const stat = await lstat(path, { bigint: true });
    const children = [];
    if (stat.isDirectory()) {
      for await (const entry of await opendir(path)) {
        children.push([entry.name, entry.isDirectory() ? "directory" : entry.isSymbolicLink() ? "link" : "file", entry.isSymbolicLink() ? await readlink(join(path, entry.name)) : undefined]);
        if (children.length >= 16) break;
      }
    }
    console.log(JSON.stringify({ root, kind: stat.isDirectory() ? "directory" : stat.isSymbolicLink() ? "link" : "file",
      inode: String(stat.ino), device: String(stat.dev), changedMs: String(stat.ctimeMs), children,
      target: stat.isSymbolicLink() ? await readlink(path) : undefined }));
  } catch (error) { console.log(JSON.stringify({ root, error: error.code })); }
  try {
    const file = await open(join(packageRoot, "package.json"), "r");
    try {
      const { size } = await file.stat();
      if (size <= 32 * 1024) {
        const info = JSON.parse(await file.readFile("utf8"));
        console.log(JSON.stringify({ root, manifest: info.name, workspaceCount: Array.isArray(info.workspaces) ? info.workspaces.length : undefined }));
      }
    } finally { await file.close(); }
  } catch (error) { console.log(JSON.stringify({ root, manifestError: error.code })); }
}

import { lstat, statfs } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.cwd());
const source = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
const { repositoryPartitionBaseDirectoryV1 } = await import(pathToFileURL(source).href);
const paths = ["dependencies", "diagnostics", "graph", "leases", "nx", "tools", "rust", "products"].map(id =>
  ({ id, directory: repositoryPartitionBaseDirectoryV1(root, id) }));
const filesystem = await statfs(root, { bigint: true });
console.log(JSON.stringify({ hostFreeMiB: Number(filesystem.bavail * filesystem.bsize / 1_048_576n) }));
const inode = async (path: string) => {
  try { const stat = await lstat(path); return { device: stat.dev, inode: stat.ino, size: stat.size }; }
  catch (error) { return { error: error.code }; }
};
const mounts = Bun.spawn(["/usr/bin/hdiutil", "info", "-plist"], { stdout: "pipe", stderr: "ignore" });
const timer = setTimeout(() => mounts.kill(), 8000);
try {
  const raw = await new Response(mounts.stdout).arrayBuffer();
  const exit = await mounts.exited;
  const converted = exit === 0 ? Bun.spawnSync(["/usr/bin/plutil", "-convert", "json", "-o", "-", "--", "-"], { stdin: new Uint8Array(raw), stderr: "ignore" }) : undefined;
  const attached = converted?.exitCode === 0 ? JSON.parse(converted.stdout.toString()).images : [];
  for (const { id, directory } of paths) {
    const entities = attached.filter(image => image["image-path"] === join(directory, "fixed.dmg")).flatMap(image =>
      image["system-entities"].map(entity => ({ device: entity["dev-entry"], mount: entity["mount-point"] })));
    const [base, image, directoryImage, mount] = await Promise.all([inode(directory), inode(join(directory, "fixed.dmg")), inode(join(directory, "fixed.dir")), inode(join(directory, "m"))]);
    console.log(JSON.stringify({ id, directory, base, image, directoryImage, mount, entities, hdiutilExit: exit, plutilExit: converted?.exitCode }));
  }
} finally {
  clearTimeout(timer);
}

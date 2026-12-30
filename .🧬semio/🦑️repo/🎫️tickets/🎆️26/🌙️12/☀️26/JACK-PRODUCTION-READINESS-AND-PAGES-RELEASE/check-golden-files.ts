import { readdir, statfs } from "node:fs/promises";
import { join } from "node:path";
const dir = join(import.meta.dirname, "🗑️generated");
const fs = await statfs(dir);
console.log(JSON.stringify({ freeGiB: fs.bavail * fs.bsize / 1024 ** 3, files: (await readdir(dir)).filter(x => x.includes("golden-overlay")) }));

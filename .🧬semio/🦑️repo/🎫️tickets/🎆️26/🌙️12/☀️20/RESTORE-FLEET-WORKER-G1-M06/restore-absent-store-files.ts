import { createHash, randomUUID } from "node:crypto";
import { linkSync, lstatSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const root = process.cwd();
const marker = ".cache/f/boot/rebaseline.json";
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const plan = JSON.parse(readFileSync(join(generated, "recover-absent-plan.json"), "utf8")) as Array<{ path: string; sha: string }>;

for (const { path, sha } of plan) {
  const target = resolve(root, path);
  if (!lstatSync(marker).isFile() || relative(root, target) !== path || path.startsWith("..") || target.length > 256 || !/^[a-f0-9]{64}$/.test(sha)) throw Error("Invalid recovery input: " + path);
  const bytes = readFileSync(join("/Volumes/semio-store/v1/blobs", sha.slice(0, 2), sha));
  if (digest(bytes) !== sha) throw Error("Fleet blob digest differs");
  let directory = root;
  for (const component of path.split("/").slice(0, -1)) {
    directory = join(directory, component);
    try { mkdirSync(directory); } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
    if (!lstatSync(directory).isDirectory()) throw Error("Non-directory parent: " + directory);
  }
  const scratch = join(generated, randomUUID());
  writeFileSync(scratch, bytes, { flag: "wx" });
  try {
    try { linkSync(scratch, target); } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
  } finally { unlinkSync(scratch); }
  if (!lstatSync(target).isFile() || digest(readFileSync(target)) !== sha) throw Error("Existing bytes preserved: " + path);
  console.log(JSON.stringify({ restored: path, sha }));
}

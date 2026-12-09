#!/usr/bin/env repo
import { existsSync, lstatSync, readdirSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const uid = process.getuid?.();
const root = uid === undefined ? undefined : join(tmpdir(), "semio-repo", String(uid));
const cutoff = Date.now() - 24 * 60 * 60 * 1000;
const apply = process.argv.includes("--apply");
let files = 0, bytes = 0;
if (root && existsSync(root)) for (const name of readdirSync(root)) {
  const tag = /^plans-([a-f0-9]{12})$/u.exec(name)?.[1];
  if (!tag) continue;
  const active = () => existsSync(join(root, `host-${tag}.json`)) || existsSync(join(root, `h-${tag}.sock`));
  const directory = join(root, name);
  if (active() || !lstatSync(directory, { throwIfNoEntry: false })?.isDirectory()) continue;
  for (const entry of readdirSync(directory)) {
    if (active()) break;
    if (!/^[a-f0-9]{64}\.json$/u.test(entry)) continue;
    const file = join(directory, entry), stat = lstatSync(file, { throwIfNoEntry: false });
    if (!stat?.isFile() || stat.mtimeMs >= cutoff) continue;
    if (apply) {
      try { unlinkSync(file); }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") continue;
        throw error;
      }
    }
    files++;
    bytes += stat.blocks * 512;
  }
}
console.log(JSON.stringify({ operation: apply ? "removed" : "eligible", files, allocatedBytes: bytes }));

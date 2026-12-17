import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, lstatSync, realpathSync, statfsSync, unlinkSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const home = homedir();
const current = join(home, ".lv.sparseimage");
const retired = join(home, ".lv.asif");
const plist = execFileSync("hdiutil", ["info", "-plist"], { timeout: 5000, maxBuffer: 8 * 1024 ** 2 });
const inventory = JSON.parse(execFileSync("plutil", ["-convert", "json", "-o", "-", "--", "-"], { input: plist, encoding: "utf8", timeout: 5000, maxBuffer: 8 * 1024 ** 2 }));
if (!Array.isArray(inventory.images) || !inventory.images.length) throw Error("The disk image attachment inventory was unavailable.");
const attachments = (path: string) => inventory.images.filter(image => {
  const name = image["image-path"];
  if (typeof name !== "string") return false;
  try { return realpathSync(name) === realpathSync(path); } catch { return name === path; }
});
const mountsOf = (path: string) => attachments(path).flatMap(image => (image["system-entities"] ?? []).map(entity => entity["mount-point"]).filter(Boolean));
for (const path of [current, retired]) {
  const file = lstatSync(path, { throwIfNoEntry: false });
  if (!file?.isFile()) continue;
  console.log(JSON.stringify({ path, allocatedBytes: file.blocks * 512, modified: file.mtime.toISOString(), uid: file.uid, size: file.size, mounts: mountsOf(path), attached: attachments(path).length }));
}
if (process.argv[2] === "--retire-detached") {
  const identified = lstatSync(retired);
  if (!identified.isFile() || identified.nlink !== 1 || identified.uid !== process.getuid?.() || identified.size !== Number(process.argv[3]) || identified.mtime.toISOString() !== process.argv[4]) {
    throw Error("The detached cache backing does not match the observed file.");
  }
  if (attachments(retired).length !== 0 || !mountsOf(current).includes(join(home, ".lv")) || existsSync(join(home, ".lv.lock"))) {
    throw Error("The active and retired backing state changed.");
  }
  const users = spawnSync("lsof", ["-Fpn", "--", retired], { encoding: "utf8", timeout: 5000 });
  if (users.error || users.status !== 1 || users.stdout.trim() || users.stderr.trim()) throw Error("Could not verify that the retired backing has no open handles.");
  const finalIdentity = lstatSync(retired);
  if (finalIdentity.dev !== identified.dev || finalIdentity.ino !== identified.ino || finalIdentity.mtimeMs !== identified.mtimeMs || finalIdentity.size !== identified.size) throw Error("The retired backing was replaced during verification.");
  const free = () => {
    const volume = statfsSync(home);
    return volume.bavail * volume.bsize;
  };
  const before = free();
  unlinkSync(retired);
  console.log(JSON.stringify({ retired, before, after: free() }));
}

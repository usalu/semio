import { execFileSync } from "node:child_process";
import { lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const [placement, policyOwner, leases, mounts, remover, name, digest] = process.argv.slice(2);
if (!/^o-[a-f0-9]{12}$/u.test(name) || !/^[a-f0-9]{64}$/u.test(digest)) throw Error("Provide the abandoned overlay's exact name and digest.");
const load = (owner: string) => import(pathToFileURL(resolve(owner)).href);
const { landOverlayBaseV1 } = await load(placement);
const { readSnapshotPolicyV1 } = await load(policyOwner);
const { snapshotLeaseOwnerV1, snapshotLeaseTakeV1, snapshotRequireLeaseV1 } = await load(leases);
const { snapshotMountsV1 } = await load(mounts);
const { landRemoveOverlayV1 } = await load(remover);
const workspace = process.cwd();
const base = landOverlayBaseV1(workspace);
const directory = join(base, name);
const policy = readSnapshotPolicyV1().storage;
const leaseBase = join(base, policy.directory);
if (snapshotLeaseOwnerV1(leaseBase, name, policy.lockSuffix) !== undefined) throw Error("The overlay has a live owner.");
const release = await snapshotLeaseTakeV1(leaseBase, name, policy.lockSuffix, process.pid, false);
if (!release) throw Error("Could not claim the overlay's exact lease.");
const isUnder = (path: string) => {
  const suffix = relative(directory, path);
  return suffix === "" || (suffix !== ".." && !suffix.startsWith(".." + sep) && resolve(directory, suffix) === path);
};
const freeBytes = () => {
  const row = statfsSync(base);
  return row.bsize * row.bavail;
};
try {
  const original = lstatSync(directory);
  const source = lstatSync(join(directory, "w"));
  const receipt = JSON.parse(readFileSync(join(directory, "w", ".snapshot.json"), "utf8"));
  if (!original.isDirectory() || !source.isDirectory() || original.dev !== source.dev || receipt.origin !== workspace || receipt.digest !== digest) throw Error("The overlay custody does not match the recorded abandoned GIS cut.");
  if (snapshotMountsV1().some(isUnder)) throw Error("The abandoned overlay contains a mount.");
  const openDirectories = execFileSync("lsof", ["-d", "cwd", "-Fn"], { encoding: "utf8", maxBuffer: 8 * 1024 ** 2 });
  if (openDirectories.split("\n").some(line => line.startsWith("n/") && isUnder(line.slice(1)))) throw Error("A live process still uses the overlay.");
  snapshotRequireLeaseV1(release, leaseBase, name, policy.lockSuffix);
  const current = lstatSync(directory);
  if (current.dev !== original.dev || current.ino !== original.ino) throw Error("The overlay was replaced while being checked.");
  const before = freeBytes();
  const failure = await landRemoveOverlayV1(directory);
  if (failure) throw Error("The overlay owner could not retire the directory: " + failure);
  console.log(JSON.stringify({ name, digest, before, after: freeBytes(), retired: true }));
} finally {
  release();
}

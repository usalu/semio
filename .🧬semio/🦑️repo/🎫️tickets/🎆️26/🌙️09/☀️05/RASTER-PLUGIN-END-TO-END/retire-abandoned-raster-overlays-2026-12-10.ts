import { execFileSync } from "node:child_process";
import { equal } from "node:assert/strict";
import { lstatSync, readFileSync, readdirSync, realpathSync, statfsSync } from "node:fs";
import { userInfo } from "node:os";
import { join } from "node:path";
import { landOverlayBaseV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { landRemoveOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import { readSnapshotPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import { snapshotLeaseTakeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const source = process.cwd();
const storage = readSnapshotPolicyV1().storage;
const base = landOverlayBaseV1(source);
const locks = join(base, storage.directory);
const available = () => {
  const size = statfsSync(base, { bigint: true });
  return Number(size.bavail * size.bsize);
};
const candidates = [
  ["o-aef025189131", 37597, "37597.6d0f8812388f6852"],
  ["o-65a8c5c5fc64", 63735, "63735.9ddc13b5f621df59"],
] as const;

for (const [name, owner, generation] of candidates) {
  const directory = join(base, name);
  const marker = join(locks, name + storage.lockSuffix);
  equal(realpathSync(directory), directory);
  const identity = lstatSync(directory);
  equal(identity.isDirectory(), true);
  equal(readdirSync(directory).join(), "w");
  equal(readFileSync(join(marker, "generation"), "utf8"), generation);
  equal(Number(readFileSync(join(marker, "owner"), "utf8")), owner);
  equal(Date.now() - identity.mtimeMs > 8 * 60 * 60 * 1000, true);
  try {
    process.kill(owner, 0);
    throw new Error(`Overlay owner still exists: ${owner}`);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
  }

  const release = await snapshotLeaseTakeV1(locks, name, storage.lockSuffix, process.pid, false);
  if (!release) throw new Error(`Overlay custody is held: ${name}`);

  try {
    const current = lstatSync(directory);
    equal(current.dev, identity.dev);
    equal(current.ino, identity.ino);
    equal(current.isDirectory(), true);
    const open = execFileSync("/usr/sbin/lsof", ["-nP", "-a", "-u", userInfo().username, "-Fn"], { encoding: "utf8", timeout: 10000, maxBuffer: 8 * 1024 * 1024 });
    equal(open.split("\n").some((entry) => entry === `n${directory}` || entry.startsWith(`n${directory}/`)), false);

    const scan = [directory];
    for (const parent of scan) {
      for (const entry of readdirSync(parent, { withFileTypes: true })) {
        if (!entry.isDirectory()) continue;
        const subdirectory = join(parent, entry.name);
        const info = lstatSync(subdirectory);
        equal(info.dev, current.dev, subdirectory);
        equal(info.isDirectory(), true, subdirectory);
        scan.push(subdirectory);
      }
    }

    const before = available();
    const failure = await landRemoveOverlayV1(directory);
    if (failure) throw new Error(`Removing ${name} failed: ${failure}`);
    equal(lstatSync(directory, { throwIfNoEntry: false }), undefined);
    console.log(JSON.stringify({ overlay: name, hostBytesBefore: before, hostBytesAfter: available() }));
  } finally {
    release();
  }
}

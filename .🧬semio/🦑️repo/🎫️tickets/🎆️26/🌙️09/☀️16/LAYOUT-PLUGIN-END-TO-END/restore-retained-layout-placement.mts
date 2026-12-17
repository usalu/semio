import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { existsSync, lstatSync, readFileSync, readdirSync, realpathSync, renameSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const workspace = realpathSync(process.cwd());
const base = join(workspace, ".cache/b");
const original = join(base, "r");
const retained = join(base, "birth-e7600524531b52685540a7a6");
const carried = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "carried-run32-r");
const leaseDirectory = join(base, "l/m/data");
const parentUuid = "B5D7872A-EC1E-4A80-BA3A-D03ED90C2E7E";
const compilerUuid = "CB5C0E6A-752C-4781-84B3-8576531CE309";
const compilerBacking = join(homedir(), "Library/Caches/semio/layout-compiler/volume.sparseimage");
const compilerMount = (root: string) => join(root, "m/vl/c");
const apply = process.argv.includes("--apply");
assert.equal(process.platform, "darwin");

const exec = (command: string, args: string[], input?: string) =>
  execFileSync(command, args, { encoding: "utf8", input, timeout: ["mount", "unmount"].includes(args[0]) ? 30000 : 8000, maxBuffer: 1 << 20 });
const info = (device: string) => exec("/usr/sbin/diskutil", ["info", "-plist", device]);
const field = (value: string, key: string) => exec("/usr/bin/plutil", ["-extract", key, "raw", "-o", "-", "-"], value).trim();
const assertDisk = (device: string, uuid: string, mount: string) => {
  const value = info(device);
  assert.equal(field(value, "VolumeUUID"), uuid);
  assert.equal(field(value, "MountPoint"), mount);
};
const exactEntries = (path: string, entries: string[]) => assert.deepEqual(readdirSync(path).sort(), entries);
const assertOriginal = () => {
  const directory = lstatSync(original);
  assert(directory.isDirectory() && directory.dev === 16777234 && directory.ino === 87712996);
  exactEntries(original, ["m"]);
  exactEntries(join(original, "m"), ["timing"]);
  exactEntries(join(original, "m/timing"), ["cargo-phases.jsonl"]);
  const event = JSON.parse(readFileSync(join(original, "m/timing/cargo-phases.jsonl"), "utf8"));
  assert.equal(event.pid, 85860);
  assert.equal(event.point, "end");
  assert.equal(event.build, "e3092d4b2d995c29");
  assert.throws(() => process.kill(event.pid, 0), { code: "ESRCH" });
};
const assertUnderlying = (root: string) => {
  const underlying = lstatSync(join(root, "m"));
  assert(underlying.isDirectory() && underlying.dev === 16777234 && underlying.ino === 84221237);
};
const assertRetained = (root: string, mounted = true) => {
  const path = lstatSync(root);
  assert(path.isDirectory() && path.dev === 16777234 && path.ino === 84221236);
  const backing = lstatSync(join(root, "fixed.dmg"));
  assert(backing.isFile() && backing.dev === path.dev && backing.ino === 84221250);
  const expected = createHash("sha256").update(original + "\0" + [path.dev, path.ino, path.mode].join(":")).digest("hex").slice(0, 24);
  assert.equal(expected, "e7600524531b52685540a7a6");
  assertDisk("disk13s1", parentUuid, mounted ? join(root, "m") : "");
  if (mounted) {
    assert.equal(lstatSync(compilerMount(root)).dev, lstatSync(join(root, "m")).dev);
    exactEntries(compilerMount(root), []);
  } else assertUnderlying(root);
};
const assertAttachedCompiler = () => {
  assertDisk("disk9s1", compilerUuid, "");
  const groups = exec("/usr/bin/hdiutil", ["info"]).split(/={20,}/);
  assert(groups.some(group => group.includes(compilerBacking) && /\/dev\/disk9s1\s/.test(group)));
};

assert(lstatSync(leaseDirectory).isDirectory());
const { acquireQueuedResourceLease } = await import(pathToFileURL(join(workspace, "🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts")).href);
const { acquireResourceLeaseNamespaceGuardV1 } = await import(pathToFileURL(join(workspace, "🧰️framework/🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts")).href);
const signal = AbortSignal.timeout(120000);
const held = [];
try {
  for (const partition of [original, retained].sort()) {
    held.push(await acquireResourceLeaseNamespaceGuardV1({ directory: leaseDirectory, partition }, () => acquireQueuedResourceLease({
      directory: leaseDirectory, resource: "native-fixed-image:" + partition, mode: "exclusive",
      owner: randomBytes(16).toString("base64url"), signal, timeoutMs: 4000,
    })));
  }
  assertOriginal();
  const parentMounted = field(info("disk13s1"), "MountPoint") !== "";
  assertRetained(retained, parentMounted);
  assertAttachedCompiler();
  assert(!existsSync(carried));
  if (apply) {
    if (parentMounted) exec("/usr/sbin/diskutil", ["unmount", "disk13s1"]);
    let movedAside = false;
    let restored = false;
    let mountedParent = false;
    let mountedCompiler = false;
    try {
      assertDisk("disk13s1", parentUuid, "");
      assertUnderlying(retained);
      renameSync(original, carried);
      movedAside = true;
      renameSync(retained, original);
      restored = true;
      exec("/usr/sbin/diskutil", ["mount", "nobrowse", "-mountPoint", join(original, "m"), "disk13s1"]);
      mountedParent = true;
      assertRetained(original);
      exec("/usr/sbin/diskutil", ["mount", "nobrowse", "-mountPoint", compilerMount(original), "disk9s1"]);
      mountedCompiler = true;
      assertDisk("disk9s1", compilerUuid, compilerMount(original));
    } catch (issue) {
      if (mountedCompiler) {
        assertDisk("disk9s1", compilerUuid, compilerMount(original));
        exec("/usr/sbin/diskutil", ["unmount", "disk9s1"]);
      }
      assertAttachedCompiler();
      if (mountedParent) {
        assertDisk("disk13s1", parentUuid, join(original, "m"));
        exec("/usr/sbin/diskutil", ["unmount", "disk13s1"]);
      }
      assertDisk("disk13s1", parentUuid, "");
      if (restored) {
        assert.equal(lstatSync(original).ino, 84221236);
        renameSync(original, retained);
      }
      if (movedAside) renameSync(carried, original);
      exec("/usr/sbin/diskutil", ["mount", "nobrowse", "-mountPoint", join(retained, "m"), "disk13s1"]);
      assertRetained(retained);
      throw issue;
    }
  }
  const warmGraphRetained = apply && existsSync(join(compilerMount(original), "r/m/components/runs/wjbToll/l/unit-graph-prototype-00.json"));
  console.log(JSON.stringify({ applied: apply, original, retained, carried, parentUuid, compilerUuid, compilerMount: compilerMount(original), warmGraphRetained }));
} finally {
  for (const lease of held.reverse()) lease.release();
}

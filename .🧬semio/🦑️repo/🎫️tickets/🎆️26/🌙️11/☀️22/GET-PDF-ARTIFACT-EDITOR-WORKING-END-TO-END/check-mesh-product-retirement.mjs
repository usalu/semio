import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [gate, fixture, scratch] = process.argv.slice(2);
const { meshCollectV1, meshGateVersionV1 } = await import(pathToFileURL(gate).href);
const { images } = JSON.parse(readFileSync(fixture, "utf8"));
const home = mkdtempSync(join(scratch, "mesh-owner-"));
try {
  const entry = join(home, "entry");
  const worktree = join(home, "worktree");
  const directory = join(home, "mesh");
  const environment = { HOME: home, SEMIO_FLEET_ENTRY_DIR: entry, SEMIO_FLEET_MESH_DIR: directory };
  mkdirSync(entry, { recursive: true });
  writeFileSync(join(entry, "entry.json"), JSON.stringify({ version: 1, worktree }));
  const now = Date.now();
  const old = new Date(now - 2 * 86400000);
  for (const { name } of images) {
    const root = join(worktree, ".cache", "b", name);
    mkdirSync(join(root, "m"), { recursive: true });
    writeFileSync(join(root, "fixed.dmg"), "image");
    writeFileSync(join(root, "image.json"), "{}");
    utimesSync(join(root, "fixed.dmg"), old, old);
  }
  const detached = [];
  const report = meshCollectV1(directory, "macos", environment, 24 * 2 ** 30, now, {
    free: () => 10 * 2 ** 30,
    mounted: mount => images.some(row => row.mounted && mount === join(worktree, ".cache", "b", row.name, "m")),
    open: () => [],
    detach: mount => { detached.push(mount); return true; },
  });
  const actual = images.map(({ name }) => ({
    name,
    state: report.images.find(row => row.name === name)?.state,
    backing: existsSync(join(worktree, ".cache", "b", name, "fixed.dmg")),
    detached: detached.includes(join(worktree, ".cache", "b", name, "m")),
  }));
  assert.deepEqual(actual, images.map(({ name, mounted, retain }) => ({
    name,
    state: retain ? "held" : "removed",
    backing: retain,
    detached: mounted && !retain,
  })));
  console.log(JSON.stringify({ runtime: process.version, meshGateVersionV1, images: actual }));
} finally {
  rmSync(home, { recursive: true });
}

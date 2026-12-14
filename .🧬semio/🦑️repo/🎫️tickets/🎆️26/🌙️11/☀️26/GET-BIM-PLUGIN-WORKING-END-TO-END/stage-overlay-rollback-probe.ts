import "./stage-overlay-rollback-preload.ts";
import assert from "node:assert/strict";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { STAGE_RUN_PROTOCOL_V1, withStageOverlayV1 } = await import(
  pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run", "🟦️.ts")).href
);
const directory = mkdtempSync(join(import.meta.dir, "🗑️generated", "xd-check-"));
const live = join(directory, "live");
const stage = join(directory, "stage");
const paths = ["✏️s/c/kept.txt", ".🧬semio/kept.txt", "🌎️hub/kept.txt"];
const request = { root: live, directory: stage, files: [], language: "en", environment: {} };
const ports = {
  rule: { ...STAGE_RUN_PROTOCOL_V1, maximumOverlayCharacters: 512 },
  journal: null,
  overlayBase: join(directory, "base"),
  build: async () => {},
};

function put(root: string, file: string, text: string) {
  const target = join(root, file);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, text);
}

try {
  put(stage, "tree/✏️s/c/new.txt", "staged");
  put(stage, "stage.json", JSON.stringify({
    version: 1, id: "stage", lane: "T1", title: "Test", bases: { "✏️s/c/new.txt": null }, deletes: [],
  }));
  for (const file of paths) put(live, file, "original");

  const overlay = await withStageOverlayV1(request, ports, async (target: string) => target);
  const describe = () => paths.map(file => {
    const target = join(overlay, file);
    try { return { contents: readFileSync(target, "utf8"), inode: lstatSync(target).ino }; }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  });
  const held = describe();
  for (const file of paths) put(live, file, "different and newer");
  const stop = new AbortController();
  const unexpected = async () => { throw Error("Cancelled assembly reached its consumer"); };

  await assert.rejects(withStageOverlayV1(
    { ...request, signal: stop.signal },
    { ...ports, build: async () => { stop.abort(); } },
    unexpected,
  ), { code: "cancelled" });
  assert.deepEqual(describe(), held, "Cancelled assembly must restore all original inodes");
  assert.equal(existsSync(overlay + ".real"), false);
  const failure = Error("assembly stopped");
  await assert.rejects(withStageOverlayV1(
    request, { ...ports, build: async () => { throw failure; } }, unexpected,
  ), error => error === failure);
  assert.deepEqual(describe(), held, "Failed assembly must not refresh any held tree");
  if (process.env.SEMIO_STAGE_ROLLBACK_PROBE?.startsWith("abandoned-")) {
    const abandoned = overlay + ".real";
    mkdirSync(abandoned);
    for (const folder of STAGE_RUN_PROTOCOL_V1.realFolders) renameSync(join(overlay, folder), join(abandoned, folder));
    for (const file of paths) put(overlay, file, "partial build folder");
    await assert.rejects(withStageOverlayV1(
      request, { ...ports, build: async () => { throw failure; } }, unexpected,
    ), error => error === failure);
    assert.deepEqual(describe(), held, "A retry must recover folders parked by an interrupted process");
    assert.equal(existsSync(abandoned), false);
  }
  await withStageOverlayV1(request, ports, async () => {
    assert.deepEqual(describe().map(row => row?.contents), paths.map(() => "different and newer"));
  });
  console.log(JSON.stringify({ retainedOnCancel: paths, retainedOnFailure: paths, refreshedOnRetry: paths }));
} finally {
  rmSync(directory, { recursive: true, force: true });
}

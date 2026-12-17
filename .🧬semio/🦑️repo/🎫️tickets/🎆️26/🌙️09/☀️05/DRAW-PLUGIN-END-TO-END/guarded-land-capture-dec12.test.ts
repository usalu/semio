import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { chmod, lstat, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { landCheckoutV1, landDeleteV1, landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { captureLandStageV1 } from "./guarded-land-capture-adapter-dec12.ts";

const source = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const staged = process.env.DRAW_CHECKOUT_CAPTURE_STAGE;
if (staged) Bun.plugin({ name: "guarded-capture", setup(build) {
  build.onLoad({ filter: /📸️checkout-snapshot[\\/]🟦️\.ts$/ }, () => ({ contents: readFileSync(staged, "utf8"), loader: "ts" }));
  build.onLoad({ filter: /📸️checkout-snapshot[\\/]📦️row-table[\\/]🟦️\.ts$/ }, () => ({ contents: readFileSync(staged.replace("guarded-checkout-", "guarded-rows-"), "utf8"), loader: "ts" }));
} });
const capture = await import(source);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
async function fixture(body) {
  const scratch = await mkdtemp(join(generated, "land-"));
  const workspace = join(scratch, "w"), stage = join(scratch, "l");
  const request = { workspace, state: join(scratch, "m"), environment: { SEMIO_LAND_CACHE: join(scratch, "s") }, entries: ["art"], settle: false, retention: { minimumFreeBytes: 0 }, observation: { settleMilliseconds: 0 } };
  try {
    await mkdir(join(workspace, "art"), { recursive: true });
    await writeFile(join(workspace, "art", "old"), "old");
    await writeFile(join(workspace, "art", "doc"), "base");
    await writeFile(join(workspace, "art", "keep"), "keep");
    landCheckoutV1(workspace, stage, ["art/doc", "art/new"], { lane: "agent", title: "Capture Land" }, workspace);
    landDeleteV1(workspace, stage, ["art/old"], workspace);
    await writeFile(join(stage, "tree", "art", "doc"), "staged");
    await writeFile(join(stage, "tree", "art", "new"), "new");
    await chmod(join(stage, "tree", "art", "new"), 0o755);
    return await body({ request, workspace, stage });
  } finally { await rm(scratch, { recursive: true, force: true }); }
}

test("captures real Land writes, deletion and mode in the exact retained checkout", async () => {
  await fixture(async ({ request, workspace, stage }) => {
    expect(landChangesetV1(stage).entries.map(x => x.path)).toEqual(["art/doc", "art/new", "art/old"]);
    const result = await captureLandStageV1(request, stage, capture.captureGuardedCheckoutSnapshotV1);
    expect(await readFile(join(result.snapshot.root, "art/doc"), "utf8")).toBe("staged");
    expect(await readFile(join(result.snapshot.root, "art/new"), "utf8")).toBe("new");
    expect(Boolean((await lstat(join(result.snapshot.root, "art/new"))).mode & 0o111)).toBe(Boolean((await lstat(join(stage, "tree", "art/new"))).mode & 0o111));
    await expect(lstat(join(result.snapshot.root, "art/old"))).rejects.toMatchObject({ code: "ENOENT" });
    expect(await readFile(join(result.snapshot.root, "art/keep"), "utf8")).toBe("keep");
    expect(await readFile(join(workspace, "art/doc"), "utf8")).toBe("base");
    expect((await capture.verifyCheckoutSnapshotV1(result.snapshot.root, { strictLinks: true, immutableFiles: true })).digest).toBe(result.snapshot.digest);
  });
});

test("refuses stale bases and stage byte drift", async () => {
  await fixture(async ({ request, workspace, stage }) => {
    await writeFile(join(workspace, "art/doc"), "stale");
    await expect(captureLandStageV1(request, stage, capture.captureGuardedCheckoutSnapshotV1)).rejects.toThrow();
    await writeFile(join(workspace, "art/doc"), "base");
    await expect(captureLandStageV1(request, stage, async (request, changes) => {
      const result = await capture.captureGuardedCheckoutSnapshotV1(request, changes);
      await writeFile(join(stage, "tree", "art", "new"), "drift");
      return result;
    })).rejects.toThrow("Land stage changed during capture");
  });
});

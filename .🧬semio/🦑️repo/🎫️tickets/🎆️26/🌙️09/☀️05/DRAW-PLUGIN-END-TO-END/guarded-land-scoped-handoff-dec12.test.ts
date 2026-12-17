import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1 } from "@semio-tech/process/routing";
import { landCheckoutV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { createNativeBuildCallerCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { withLandCapturePreparationV1 } from "./guarded-land-capture-adapter-dec12.ts";
const source = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const staged = process.env.DRAW_CHECKOUT_CAPTURE_STAGE!;
const overlayShort = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts");
const overlayShortBody = readFileSync(overlayShort, "utf8").replace("waitForSourceOverlaySpaceV1(charge,floor,control,", "waitForSourceOverlaySpaceV1(charge,0,control,");
Bun.plugin({ name: "guarded-capture-handoff", setup(build) {
  build.onLoad({ filter: new RegExp("^" + RegExp.escape(overlayShort) + "$", "u") }, () => ({ contents: overlayShortBody, loader: "ts" }));
  build.onLoad({ filter: /📸️checkout-snapshot[\\/]🟦️\.ts$/ }, () => ({ contents: readFileSync(staged, "utf8"), loader: "ts" }));
  build.onLoad({ filter: /📸️checkout-snapshot[\\/]📦️row-table[\\/]🟦️\.ts$/ }, () => ({ contents: readFileSync(staged.replace("guarded-checkout-", "guarded-rows-"), "utf8"), loader: "ts" }));
} });
const capture = await import(source);
const owner = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts"));

test("retained candidate is held by the genuine prepared overlay owner", async () => {
  const scratch = await mkdtemp(join(fileURLToPath(new URL("./🗑️generated/", import.meta.url)), "handoff-"));
  const workspace = join(scratch, "w"), stage = join(scratch, "l"), old = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = join(scratch, "s");
  try {
    await mkdir(join(workspace, "art"), { recursive: true });
    await mkdir(join(workspace, "node_modules"));
    await writeFile(join(workspace, "art/doc"), "base");
    landCheckoutV1(workspace, stage, ["art/doc"], {lane:"test",title:"Held Capture"}, workspace);
    await writeFile(join(stage, "tree/art/doc"), "staged");
    const request = {workspace, state:join(scratch,"m"), entries:["art"], retention:{minimumFreeBytes:0}, observation:{settleMilliseconds:0}};
    const argv = ["dev", "playground", "s", "react", "prototype", "--source-cut"];
    const capabilities = createNativeBuildCallerCapabilitiesV1(workspace, argv, "nx", {SEMIO_BUILD_MODE:"prototype"});
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:land-handoff",maximumElapsedMilliseconds:60000},capabilities,Date.now()), async invocation => {
      let escaped;
      const control = createIssuedResourceControlV1(invocation, "test:land-handoff", 0);
      await expect(withLandCapturePreparationV1(request, stage, invocation, argv, {}, async () => {})).rejects.toThrow();
      await withLandCapturePreparationV1(request, stage, invocation, argv, control, async (cut, overlay, phase, result) => {
        expect(cut.sourceDigest).toBe(result.snapshot.digest);
        expect(await readFile(join(overlay.root,"art/doc"),"utf8")).toBe("staged");
        expect(owner.requireRetainedPlaygroundPreparationOverlayV1(invocation, cut, overlay, phase).sourceDigest).toBe(result.snapshot.digest);
        escaped = {cut,overlay,control:phase};
      });
      expect(() => owner.requireRetainedPlaygroundPreparationOverlayV1(invocation, escaped.cut, escaped.overlay, escaped.control)).toThrow();
    });
  } finally { if (old === undefined) delete process.env.SEMIO_LAND_CACHE; else process.env.SEMIO_LAND_CACHE = old; await rm(scratch,{recursive:true,force:true}); }
});

/** 🫙️ Image tiles through the real raster wasm guest in the React host: load while blobs are missing, store, the retry
 *  that then succeeds, and a load after reopening. Needs a served raster component built with the tile mounts.
 *  bun 🔬️raster-tiles-check.ts <address> */
import { join } from "node:path";
import { report, runCheck, type Check } from "./🔬️raster-check-harness.ts";
import * as app from "./🔬️raster-check-app.ts";

const LOADED = /^Loaded [1-9]\d* image tile blobs\.$/u;
const STORED = /^Stored [1-9]\d* image tile blobs\.$/u;
const WAITING = "Waiting for parts of the image.";

const check: Check = {
  name: "image-tiles",
  title: "image tiles are stored, retried and loaded by the guest",
  async run(context) {
    const page = await app.open(context);
    const notice = (text: string | RegExp) => page.getByText(text, { exact: true }).first();
    await app.chooseExample(page, "Emblem Study");
    await notice(WAITING).waitFor({ timeout: 90_000 });
    context.observed("opening dispatched a load that reports missing blobs");
    await app.runPalette(page, "Store Image Tiles", "storeImageTiles");
    await notice(STORED).waitFor({ timeout: 120_000 });
    context.observed("the guest wrote every blob");
    await notice(LOADED).waitFor({ timeout: 30_000 });
    context.observed("the retry found the blobs without a new edit");
    await page.reload({ waitUntil: "commit" });
    await page.waitForFunction(() => document.querySelector("[data-semio-os-ready]"), null, { timeout: 180_000, polling: 100 });
    await app.chooseExample(page, "Emblem Study");
    await notice(LOADED).waitFor({ timeout: 90_000 });
    context.observed("after reopening the load finds them in the browser blob store");
    context.note("not covered here: cancel of a running store, and a remote edit from a second user");
  },
};

const address = process.argv[2];
if (!address) throw new Error("usage: bun 🔬️raster-tiles-check.ts <address>");
const result = await runCheck(check, address, join(import.meta.dir, "🗑️generated", "raster-checks"));
report(result);
process.exit(result.outcome === "pass" ? 0 : 1);

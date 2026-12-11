/** 🫗️ A pass of the model export holds one asset and one query at a time: the heap after a forced collection does not grow from the second pose to the last of one asset, nor from the second asset to the last of several.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { assetPathsFromFiles, readStreamedAsset } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";

const ASSETS = ["tealight", "desktop-monitor", "electricity-meter", "pendant-lamp", "used-crt-television"];
const BOUND_MB = 16;
const bun = (globalThis as { Bun?: { gc(force: boolean): void } }).Bun;
setFlagsFromString("--expose-gc");
const collect: () => void = bun === undefined ? (runInNewContext("gc") as () => void) : () => bun.gc(true);
const collected = (): number => {
  collect();
  return process.memoryUsage().heapUsed / 1048576;
};
const assetOf = async (id: string) => readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === id)!).then((s) => s.asset);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "heap-across-poses": {
      subject: async () => {
        const asset = await assetOf("used-crt-television");
        expect(asset.poses.length).toBeGreaterThanOrEqual(5);
        const heaps: number[] = [];
        for (const pose of asset.poses) {
          expect((await writeGlb(asset, { style: "realistic", pose: pose.id })).length).toBeGreaterThan(0);
          heaps.push(collected());
        }
        expect(heaps[heaps.length - 1]! - heaps[1]!).toBeLessThan(BOUND_MB);
        return { projection: { poses: asset.poses.length, boundMb: BOUND_MB, bounded: true } };
      },
    },
    "heap-across-assets": {
      subject: async () => {
        const heaps: number[] = [];
        for (const id of ASSETS) {
          const asset = await assetOf(id);
          expect((await writeGlb(asset, { style: "realistic", pose: asset.poses[0]!.id })).length).toBeGreaterThan(0);
          heaps.push(collected());
        }
        expect(heaps[heaps.length - 1]! - heaps[1]!).toBeLessThan(BOUND_MB);
        return { projection: { assets: ASSETS.length, boundMb: BOUND_MB, bounded: true } };
      },
    },
  },
});

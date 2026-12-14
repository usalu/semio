#!/usr/bin/env repo
/** ⏱️ Times modelOf per asset and scale for the glyph-size case: the forces view of every pose and clip, the thermal view of one pose, a second identical call; `repo ./glyph-profile.ts`. */
import { authoredScales, modelOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { catalogAssetsWithVolume } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
import { scaledFigure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️volumes/🟦️.ts";
const assets = [scaledFigure(), ...catalogAssetsWithVolume(["cantilever-balcony", "tied-canopy", "electric-fan-heater"])];
const ms = async (f: () => Promise<unknown>): Promise<number> => { const t = performance.now(); await f(); return Math.round(performance.now() - t); };
for (const asset of assets) {
  const row: Record<string, unknown> = { id: asset.id, poses: asset.poses.length, clips: asset.clips.length };
  for (const scale of authoredScales(asset.volumes)) {
    row[`forces${scale}`] = await ms(() => modelOf(asset, { style: "realistic", scale, view: "forces" }));
    row[`forces${scale}again`] = await ms(() => modelOf(asset, { style: "realistic", scale, view: "forces" }));
    row[`thermalStand${scale}`] = await ms(() => modelOf(asset, { style: "realistic", scale, view: "thermal", poses: [asset.poses[0]!.id], clips: [] }));
  }
  console.log(JSON.stringify(row));
}

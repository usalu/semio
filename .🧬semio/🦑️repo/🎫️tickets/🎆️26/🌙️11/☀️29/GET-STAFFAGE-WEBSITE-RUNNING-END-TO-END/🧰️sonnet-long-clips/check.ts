/** usage: bun check.ts <asset> <clip> <view,…> [scale] : builds the model of each view and plays the clip a second time, comparing every raw bone, glyph and colour sample with the document's tracks */
import { KEY_TOLERANCE } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { checkSamples } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🎞️track-samples/🟦️.ts";
import { catalogAssetsById } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
const [assetId, clipId, views, scale] = process.argv.slice(2) as [string, string, string, string?];
const asset = (await catalogAssetsById([assetId])).get(assetId)!;
for (const view of views.split(",")) {
  const options = { style: "realistic", scale: Number(scale ?? 100), view, poses: [], clips: [clipId] } as never;
  const started = performance.now();
  const check = await checkSamples(asset, options);
  const animation = check.document.animations[0]!;
  const tol = { translation: KEY_TOLERANCE.vector, scale: KEY_TOLERANCE.vector, rotation: KEY_TOLERANCE.rotation, colour: KEY_TOLERANCE.colour };
  const within = (Object.keys(tol) as (keyof typeof tol)[]).every((k) => check.worst[k] <= tol[k]);
  const kinds = { bone: 0, glyph: 0, colour: 0 };
  for (const t of animation.tracks) kinds["material" in t.target ? "colour" : t.target.node.startsWith("arrow") || t.target.node.startsWith("arc") || t.target.node.includes("mass") || t.target.node.includes("glyph") ? "glyph" : "bone"] += 1;
  console.log(JSON.stringify({ assetId, clipId, view, samples: check.samples, tracks: animation.tracks.length, trackKinds: kinds, totalKeys: animation.tracks.reduce((a, t) => a + t.keys.length, 0), worst: check.worst, within, seconds: Math.round((performance.now() - started) / 1000) }));
}
process.exit(0);

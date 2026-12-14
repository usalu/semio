import { catalogAssetsWithVolume } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
for (const a of catalogAssetsWithVolume()) console.log(a.id, a.clips.map((c) => c.id + ":" + c.durationS + "s@" + c.fps).join(" "), "emitters", a.thermal.emitters.length);

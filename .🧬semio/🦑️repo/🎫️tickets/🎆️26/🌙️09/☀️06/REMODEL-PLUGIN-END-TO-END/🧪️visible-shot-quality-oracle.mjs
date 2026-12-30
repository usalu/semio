/** 🖼️ Independently checks the gallery's visible quality facts against a full capture roster. */
import assert from "node:assert/strict";
import { groupBy } from "lodash-es";

const [fixture] = process.argv.slice(2);
const law = await Bun.file(fixture).json();
for (const row of law.cases) {
  const warned = groupBy(row.warnings.flatMap(warning => {
    const prefix = /^(frame-(?:blurred|unreadable|unplaced)):(\d+):/u.exec(warning);
    if (!prefix) return [];
    const payload = Buffer.from(warning.slice(prefix[0].length));
    const length = Number(prefix[2]);
    const photo = /^:(\d+):(.+)$/u.exec(payload.subarray(length).toString());
    return photo ? [{ kind: prefix[1], stream: payload.subarray(0, length).toString(), index: Number(photo[1]), asset: photo[2] }] : [];
  }), warning => warning.kind);
  const known = row.cameras.flatMap(camera => camera.capture ? [camera.capture] : []);
  const recorded = row.warnings.includes("frames-recorded");
  const all = law.streams.map(stream => new Map(stream.frames.map(frame => {
    const has = short => (warned["frame-" + short] ?? []).some(warning => warning.stream === stream.id && warning.index === frame.index && warning.asset === frame.assetId);
    const recovered = known.some(capture => capture.streamId === stream.id && capture.frameIndex === frame.index && capture.assetId === frame.assetId);
    return [frame.index, [has("blurred"), has("unreadable"), recorded ? has("unplaced") : known.length > 0 && !recovered]];
  })));
  assert.deepEqual(law.visible.map(([ordinal, index]) => all[ordinal].get(index)), row.expected, row.name);
}
console.log(JSON.stringify({ cases: law.cases.length, visibleShotsPerCase: law.visible.length }));

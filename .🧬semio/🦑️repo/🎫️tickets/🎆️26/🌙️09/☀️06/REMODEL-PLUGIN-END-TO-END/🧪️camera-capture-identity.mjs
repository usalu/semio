import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const { groupBy, find, map } = require("lodash");
const Ajv = require("ajv").default;
const schema = JSON.parse(await readFile(process.argv[3], "utf8"));
const ajv = new Ajv({ strict: false, validateFormats: false });
const validateCapture = ajv.compile(schema.$defs.CameraCapture);
const validatePose = ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/CameraPosePreview" });
const validateStream = ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/MediaStream" });
const { trajectory, cases } = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const pose of trajectory.poses) {
  assert.ok(validatePose(pose), JSON.stringify(validatePose.errors));
  if (!pose.capture) continue;
  assert.ok(validateCapture(pose.capture), JSON.stringify(validateCapture.errors));
  const { assetId, ...incomplete } = pose.capture;
  assert.ok(!validateCapture(incomplete), assetId);
  assert.ok(!validateCapture({ ...pose.capture, frameIndex: -1 }));
}
for (const item of cases) {
  for (const stream of item.streams) assert.ok(validateStream(stream), JSON.stringify(validateStream.errors));
  const streams = groupBy(item.streams, "id");
  const live = map(trajectory.poses, pose => {
    const capture = pose.capture;
    if (!capture) return null;
    const containing = streams[capture.streamId];
    if (containing?.length !== 1) return null;
    return find(containing[0].frames, { index: capture.frameIndex, assetId: capture.assetId })?.assetId ?? null;
  });
  assert.deepEqual(live, item.sources, item.name);
  const selected = find(trajectory.poses, (pose, index) => {
    return live[index] && pose.capture.streamId === item.selectedStream && pose.capture.frameIndex === 0;
  });
  assert.equal(selected?.cameraId ?? null, item.camera, item.name);
}
console.log(JSON.stringify({ cases: cases.length, cameraRecords: trajectory.poses.length }));

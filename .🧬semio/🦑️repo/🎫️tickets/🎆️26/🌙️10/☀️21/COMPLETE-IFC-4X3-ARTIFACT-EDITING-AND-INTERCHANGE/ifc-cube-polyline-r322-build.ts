/** 🧰 Composes the cube boundary diagnostics over the exact I-profile package. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r322-portable.ts";
import {cubeBoundaryUpdates} from "./ifc-cube-polyline-boundary-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const extra=cubeBoundaryUpdates();
assert.ok([...extra.updates.keys()].every(file=>!base.has(file)));
await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates:new Map([...base,...extra.updates]),plan:[...basePlan,...extra.plan],
  scope:"ifc-standalone-cube-boundary-proof",planFile:"ifc-standalone-r323-plan.json",
});

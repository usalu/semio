/** 📦 Builds the isolated cube polyline candidate through the standalone release owner. */
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {cubeBoundaryUpdates} from "./ifc-cube-polyline-boundary-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
const {updates,plan}=cubeBoundaryUpdates();
await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-standalone-advanced-polyline-boundary",planFile:"ifc-standalone-r323-plan.json",
});

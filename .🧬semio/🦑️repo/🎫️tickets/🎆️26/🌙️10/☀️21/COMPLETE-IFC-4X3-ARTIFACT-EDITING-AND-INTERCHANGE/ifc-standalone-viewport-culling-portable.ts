/** 🎨 Runs the ordinary Pages build with the optional native viewport culling proposal. */
import {createHash} from "node:crypto";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {file,preimage,viewportCullingUpdates} from "./ifc-preview-viewport-culling-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const scope="ifc-standalone-viewport-culling";
export const updates=viewportCullingUpdates();
const result=updates.get(file)!;
const after=createHash("sha256").update(result).digest("hex");
export const plan=[{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:preimage,after,bytes:Buffer.byteLength(result)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r309-plan.json",
});

/** 📦 Composes the isolated IFC4 wall owner, worker, and interactive editor. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype, railDepthClientUpdates} from "./ifc4-rail-depth-client-candidate.ts";
import {railDepthTransport} from "./ifc4-rail-depth-transport.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates = railDepthClientUpdates(railDepthTransport());
const digest = (text: string | Buffer) => createHash("sha256").update(text).digest("hex");
export const plan = [...updates].map(([file,text]) => ({
  file:relative(process.cwd(),file),before:digest(readFileSync(file)),after:digest(text),bytes:Buffer.byteLength(text),
}));
if (import.meta.main) {
  await standaloneReleaseCommand({
    app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
    scope:"ifc-standalone-ifc4-wall-quantity-depth",updates,plan,planFile:"ifc-standalone-r339-plan.json",
  });
}

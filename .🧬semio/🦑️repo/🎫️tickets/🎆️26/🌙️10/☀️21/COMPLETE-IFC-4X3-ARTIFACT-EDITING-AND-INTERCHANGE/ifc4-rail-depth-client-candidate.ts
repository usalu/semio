/** 🧰 Checks client routing and shares it with the composed IFC4 wall release. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join, relative, resolve} from "node:path";
import {applyIfc4RailDepthApp, applyIfc4RailDepthEdition} from "./ifc4-rail-depth-app-overlay.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const prototype = join(root,"🧪️prototype");
export const app = join(prototype,"app.ts");
const edition = join(prototype,"edition.ts");

export function railDepthClientUpdates(base: ReadonlyMap<string,string> = new Map()): Map<string,string> {
  const sources = new Map(base);
  sources.set(app,applyIfc4RailDepthApp(sources.get(app) ?? readFileSync(app,"utf8")));
  sources.set(edition,applyIfc4RailDepthEdition(sources.get(edition) ?? readFileSync(edition,"utf8")));
  return sources;
}

if (import.meta.main) {
  const updates = railDepthClientUpdates();
  const sha = (text: string | Buffer) => createHash("sha256").update(text).digest("hex");
  const plan = [...updates].map(([file,text]) => ({
    file:relative(process.cwd(),file),before:sha(readFileSync(file)),after:sha(text),bytes:Buffer.byteLength(text),
  }));
  await standaloneReleaseCommand({
    app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
    scope:"ifc-standalone-ifc4-wall-depth-client",updates,plan,planFile:"ifc-standalone-r339-plan.json",
  });
}

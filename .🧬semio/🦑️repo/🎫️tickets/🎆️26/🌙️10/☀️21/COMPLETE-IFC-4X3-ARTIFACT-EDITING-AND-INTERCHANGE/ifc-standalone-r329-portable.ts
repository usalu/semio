/** 📦 Builds online entry recovery against the authenticated R328 IFC editor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {plan,updates} from "./ifc-offline-online-entry-repair-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts");
assert.equal(createHash("sha256").update(readFileSync(app)).digest("hex"),"f5bb25b22b19f279785a287f2498c99077283b0e884694ab36673e14ec8791f8");
export {plan,updates};
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-online-entry-recovery",plan,updates,planFile:"ifc-standalone-r329-plan.json",
});

/** 📦 Composes the IFC2X3 replacement and unavailable-origin recovery for Pages. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as recovery from "./ifc-offline-incomplete-origin-recovery-portable.ts";
import {guardedProductionUpdates,plan as materialPlan} from "./ifc2x3-material-replace-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {composeEarlierMaterialSource} from "./ifc-earlier-material-source-composition.ts";

const directory=join(root,"🧪️prototype");
const materialReceipt=readFileSync(new URL("./ifc2x3-material-replace-plan.json",import.meta.url));
assert.equal(createHash("sha256").update(materialReceipt).digest("hex"),"568c7096963435e9f46d956fe370000d5595ea8adb667a7dbaf33b3a2307fd96");
const material=guardedProductionUpdates();
const production="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/";
const materialSources=materialPlan.filter(item=>item.file.startsWith(production));
assert.equal(materialSources.length,7);
assert.equal(materialSources.length,material.size);

export const updates=new Map(recovery.updates);
for(const item of materialSources){
  const file=resolve(item.file),source=material.get(file);
  assert.ok(source!==undefined&&!updates.has(file),file);
  updates.set(file,source);
}
export const plan=composeEarlierMaterialSource([...recovery.plan,...materialSources],updates);
assert.equal(plan.length,updates.size);
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-earlier-material-and-origin-recovery",updates,plan,planFile:"ifc-standalone-r332-plan.json",
});

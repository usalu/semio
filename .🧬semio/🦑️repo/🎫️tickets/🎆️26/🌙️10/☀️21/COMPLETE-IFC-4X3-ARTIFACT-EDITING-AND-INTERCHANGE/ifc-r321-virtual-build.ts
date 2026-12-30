/** 🧪 Projects retained IFC2X3 layer usage and paging over authenticated R320 source. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r320-portable.ts";
import {materialPanel} from "./ifc-material-pager-focus-overlay.ts";
import {app,edition,r321DomainUpdates} from "./ifc-r321-domain-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const appBody=base.get(app),editionBody=base.get(edition),panelBody=base.get(materialPanel);
assert.ok(appBody&&editionBody&&panelBody);
const extra=r321DomainUpdates(appBody,editionBody,panelBody);
const files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const original=files.get(row.file);
  if(original)assert.equal(original.after,row.before);
  files.set(row.file,{...row,before:original?original.before:row.before});
}
const updates=new Map([...base,...extra.updates]),plan=[...files.values()];
assert.equal(updates.size,plan.length);
await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-r321-proof",planFile:"ifc-standalone-r321-plan.json",
});

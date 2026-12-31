/** 📦 Composes the bounded native-unit depth edit and bilingual worker recovery for R335. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedUnitDepthUpdates} from "./ifc-r335-portable.ts";
import {applyEditionResponseLocale,updates as responseUpdates} from "./ifc-edition-response-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),edition=join(directory,"edition.ts");
const hash=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
for(const [file,pin] of [
  ["ifc-edition-response-portable.ts","c37c4b01dd41e8d276a9148b538825ea5d6e596d22aba2c0dd1683b065fdefb4"],
  ["ifc-r335-portable.ts","1d6f7c4f3d8f99275294031b9fc59c614ee0173e39733a95a4085d2768b7733c"],
  ["ifc-r335-overlay.ts","4d4783dacf06b5e920a50fe529b8f4d9c1e74cbd8bfe9b16ed7a93c3d5ceff34"],
] as const)assert.equal(hash(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

export const updates=guardedUnitDepthUpdates();
const unitApp=updates.get(app),responseEdition=responseUpdates.get(edition);
assert.ok(unitApp&&responseEdition);
updates.set(app,applyEditionResponseLocale(unitApp));
updates.set(edition,responseEdition);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(text),bytes:Buffer.byteLength(text)}));
assert.equal(plan.length,3);
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-native-depth-units-and-response-recovery",updates,plan,planFile:"ifc-standalone-r335-plan.json",
});

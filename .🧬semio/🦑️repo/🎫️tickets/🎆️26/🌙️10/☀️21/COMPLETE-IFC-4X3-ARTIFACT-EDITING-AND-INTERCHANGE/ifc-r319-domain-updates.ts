/** 🏢 Composes ordered IFC4 material layers and localized open space observations. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedLayerUsageNonAppUpdates} from "./ifc4-layer-usage-portable.ts";
import {layerUsageApp} from "./ifc4-layer-usage-ui.ts";
import {openSpaceApp,openSpaceGeometry} from "./ifc-open-space-overlay.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
for(const [file,pin] of [
  ["ifc-open-space-overlay.ts","1aab187a4e15d35c6bded4d7599b70bc48eb49119ad9ee2b93751dda45cd54be"],
  ["ifc4-layer-usage-portable.ts","9660b0c996e23c4c8618347cfd837a61e0e10f428bd6cdf67ce7f1d224a95945"],
  ["ifc4-layer-usage-ui.ts","a4e73f0efcd6a166db4a7be4b67f18c3c85b522b5c9c3696e9f7be354eee9583"],
  ["ifc4-layer-usage-plan.json","a2f51297fa53972f32ca1b1e8b548d2be78cf6aec2e7dd2807b5b5674ec8061f"],
] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin);

export const app=join(root,"🧪️prototype/app.ts");
export const geometry=join(root,"🚪️io/geometry.ts");
export function r319DomainUpdates(appBase:string,geometryBase:string){
  const updates=guardedLayerUsageNonAppUpdates();
  assert.ok(!updates.has(app)&&!updates.has(geometry));
  const localized=openSpaceApp(appBase),geo=openSpaceGeometry(geometryBase);
  assert.equal(digest(localized),"8b9d0405733d0fd2e9fe4cdf374b21bfd1972241481d652b2d0bfbdabe31cb08");
  assert.equal(digest(geo),"19f1f3e36b6397ae5d961b9c0518e6f08bb4dbda42410cd887663a8ee16a8965");
  updates.set(app,layerUsageApp(localized));
  updates.set(geometry,geo);
  const known=new Map([[app,appBase],[geometry,geometryBase]]);
  const plan=Array.from(updates,([file,after])=>{
    const before=known.get(file)??(existsSync(file)?readFileSync(file,"utf8"):null);
    return {file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:before===null?null:digest(before),after:digest(after),bytes:Buffer.byteLength(after)};
  });
  return {updates,plan};
}

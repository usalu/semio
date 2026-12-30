/** 🧱 Composes retained IFC2X3 layer readings with accessible material paging. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedLayer2NonAppUpdates} from "./ifc2x3-layer-portable.ts";
import {layer2App} from "./ifc2x3-layer-ui.ts";
import {materialPanel,materialPagerFocusUpdate} from "./ifc-material-pager-focus-overlay.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
for(const [file,pin] of [
  ["ifc2x3-layer-portable.ts","2778e855b48a7f146ec515de1728f8257284ad302b51136b8231012b00c67548"],
  ["ifc2x3-layer-ui.ts","5e149176ae98aad2b22fe81cd5c09cd574e1651f517c4a01f20aab8e0608421c"],
  ["ifc2x3-layer-plan.json","fb531811dc1469ff24b2a85275a1076b37ea17173f2c47dc7dac16cd3500aa90"],
] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin);

export const app=join(root,"🧪️prototype/app.ts");
export const edition=join(root,"🧪️prototype/edition.ts");
export function r321DomainUpdates(appBase:string,editionBase:string,panelBase:string){
  assert.equal(digest(appBase),"368ca51111bf358ccc3fa64ed3fdaf00212caa68310ef9cb96ccf4c58fb7684b");
  assert.equal(digest(editionBase),"7ac8867afd96600e85e70e621504e2a15279b3475c0ab77f1e0f6987a17332cc");
  const updates=guardedLayer2NonAppUpdates(editionBase);
  const pager=materialPagerFocusUpdate(panelBase);
  assert.ok(!updates.has(app)&&!updates.has(materialPanel)&&updates.has(edition));
  updates.set(app,layer2App(appBase));
  updates.set(materialPanel,pager.after);
  const known=new Map([[app,appBase],[edition,editionBase],[materialPanel,panelBase]]);
  const plan=Array.from(updates,([file,after])=>{
    const before=known.get(file)??(existsSync(file)?readFileSync(file,"utf8"):null);
    return {file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:before===null?null:digest(before),after:digest(after),bytes:Buffer.byteLength(after)};
  });
  return {updates,plan};
}

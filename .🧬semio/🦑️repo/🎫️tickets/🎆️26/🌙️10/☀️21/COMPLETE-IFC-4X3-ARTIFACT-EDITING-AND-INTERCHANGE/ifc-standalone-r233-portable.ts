/** ⌨️ Stages exact decimal presentation and cancellation focus. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {panel,panelPreimage,updates as quantityUpdates} from "./ifc-quantity-display-overlay.ts";
import {app,appPreimage,cancelFocusUpdate} from "./ifc-cancel-focus-overlay.ts";
const root=dirname(app);
export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-quantity-display-and-cancel-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=quantityUpdates();
updates.set(app,cancelFocusUpdate());
const preimages=new Map([[panel,panelPreimage],[app,appPreimage]]);
const postimages=new Map([[panel,"d74c0c063a5aef750c9684b5e5f08cb6b167b4fa6a323a48a91a673e49fa54bc"],[app,"f274a0823736934952f37709546cb6b90a6ffe2679bb5f6b7a87f2ba4d586238"]]);
export const plan=[...updates].map(([path,updated])=>{
  const before=hash(readFileSync(path)),after=hash(updated);
  assert.equal(before,preimages.get(path));
  assert.equal(after,postimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});

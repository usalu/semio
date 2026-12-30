/** 🧬 Compose disk editing against the current prototype. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { diskRadiusApp, diskRadiusHtml } from "./ifc-disk-radius-ui-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts"),scope="ifc-disk-radius";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=join(root,"disk-radius-edit.ts");
if(existsSync(owner))throw Error("disk radius owner already exists");
if(hash(readFileSync(app))!=="0f436e479c7383b0ee84f1224e94f0280a077b8e85f749eb9d2fb3ca83fba682"||hash(readFileSync(html))!=="90e51124a24bad008d413ba5f09994a71409f869b947cb864bc3d754161f1bd0")throw Error("disk radius preimage changed");
if(hash(readFileSync(new URL("./ifc-disk-radius-candidate.ts",import.meta.url)))!=="a165df43b1e986b16a3fc71b8716494c2d102887a5e32339cf6020d10ade8440")throw Error("disk radius owner changed");
export const updates=new Map([[app,diskRadiusApp(readFileSync(app,"utf8"))],[html,diskRadiusHtml(readFileSync(html,"utf8"))],[owner,readFileSync(new URL("./ifc-disk-radius-candidate.ts",import.meta.url),"utf8")]]);
if(hash(updates.get(app)!)!=="a76dd5ee9a0cf1956131e67c4e3fbd1337adecc0c4a227b1761c580006265f7a"||hash(updates.get(html)!)!=="8ecad55a9b182e8b8d579b8e20ef070b7aba81fc030af95419b80a7ec7149164")throw Error("disk radius postimage changed");
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));

/** 🎯 Stages keyboard focus continuity on the entity and spatial paging surfaces. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-navigation-paging-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"acf094be65c3e1067884f8090d1e777faaa756eedb1cb1256619c6b6848d97af");
let updated=source;
function replace(old:string,next:string) {
  assert.equal(updated.split(old).length,2,old);
  updated=updated.replace(old,()=>next);
}
replace("spatialPrevious.onclick = () => { spatialPage--; showSpatialRows(); };\nspatialNext.onclick = () => { spatialPage++; showSpatialRows(); };",`spatialPrevious.onclick = () => {
  spatialPage--;
  showSpatialRows();
  if (spatialPrevious.disabled) spatialTitle.focus();
};
spatialNext.onclick = () => {
  spatialPage++;
  showSpatialRows();
  if (spatialNext.disabled) spatialTitle.focus();
};`);
replace("searchPrevious.onclick = () => { entityPage--; showEntityPage(); };\nsearchNext.onclick = () => { entityPage++; showEntityPage(); };",`searchPrevious.onclick = () => {
  entityPage--;
  showEntityPage();
  if (searchPrevious.disabled) entity.focus();
};
searchNext.onclick = () => {
  entityPage++;
  showEntityPage();
  if (searchNext.disabled) entity.focus();
};`);
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)}];

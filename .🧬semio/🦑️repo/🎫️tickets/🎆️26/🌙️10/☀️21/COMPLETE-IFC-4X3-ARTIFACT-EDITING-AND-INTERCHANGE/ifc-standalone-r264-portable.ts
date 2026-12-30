import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {gridMeasureApp,gridMeasureRender} from "./ifc-grid-measure-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-measurement";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const inputs=[
 [app,"a26443dd2f550f3e97d7522a59a8a302304f8e543a40e2d52efacd236bb3be5a",gridMeasureApp],
 [join(root,"render.ts"),"51ab8e937dbdbbd302f1b4ebee4efd7043cf53f59f9c194e267f4354811b37c3",gridMeasureRender],
] as const;
export const updates=new Map<string,string>();
export const plan=inputs.map(([file,before,transform])=>{
 const source=readFileSync(file,"utf8");
 assert.equal(hash(source),before,file);
 const updated=transform(source);
 updates.set(file,updated);
 return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)};
});

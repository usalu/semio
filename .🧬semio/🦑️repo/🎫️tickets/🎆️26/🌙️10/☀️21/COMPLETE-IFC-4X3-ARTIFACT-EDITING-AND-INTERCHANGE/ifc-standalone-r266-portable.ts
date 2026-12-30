import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {mixedGridApp,mixedGridHtml} from "./ifc-mixed-grid-measure-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-mixed-grid-measurement";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const inputs=[
 [app,"5a9f2bb62988e00cc2326242343b5f5124bfbba35cd6a16738e168ac86fcd81d",mixedGridApp],
 [html,"3b52df4a7703bdc334e974adf4e50c30eaa2bc0221db6efad483d351077f78fb",mixedGridHtml],
] as const;
export const updates=new Map<string,string>();
export const plan=inputs.map(([file,before,transform])=>{
 const source=readFileSync(file,"utf8");
 assert.equal(hash(source),before,file);
 const updated=transform(source);
 updates.set(file,updated);
 return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)};
});

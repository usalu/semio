import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {gridAuthoringApp,gridAuthoringHtml,gridAuthoringPreview} from "./ifc-grid-axis-authoring-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-tag-authoring";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(join(import.meta.dirname,"ifc-grid-axis-authoring-core.ts"),"utf8")
 .replaceAll("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/","./")
 .replaceAll("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/","../")
 .replaceAll("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/","../../../../../");
const inputs=[
 [app,"83230e9fcba7d22331ab97c6a9df32277612f7c4998ebc22aca19e34f966bace",gridAuthoringApp],
 [html,"ce8bb474aec1f5e76a9002e61d57776ff5c12bbfb7c1ae5ad6c8fbab7c7a0d59",gridAuthoringHtml],
 [join(root,"grid-axis-tags.ts"),null,()=>source],
 [join(root,"axis-preview.ts"),"f116511c323ba7dc8e8c5b3fefa038403d0ebbf9c32f52afe735f02fe563b786",gridAuthoringPreview],
] as const;
export const updates=new Map<string,string>();
export const plan=inputs.map(([file,before,transform])=>{
 const text=existsSync(file)?readFileSync(file,"utf8"):"";
 assert.equal(existsSync(file)?hash(text):null,before,file);
 const after=transform(text);
 updates.set(file,after);
 return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after:hash(after),bytes:Buffer.byteLength(after)};
});

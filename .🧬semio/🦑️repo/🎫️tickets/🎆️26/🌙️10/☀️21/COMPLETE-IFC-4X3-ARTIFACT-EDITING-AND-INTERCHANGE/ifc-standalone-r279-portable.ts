import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {collinearGridPlacement,previewCollinearGridAxes} from "./ifc-grid-collinear-overlay.ts";

const artifact=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const root=join(artifact,"🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-collinear-grid-axes";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const inputs=[
 [join(artifact,"🚪️io","geometry","grid-placement.ts"),"038e39934099bafe77c7bfc5a44ee2d62f93b52e55bba825f432821708416603",collinearGridPlacement],
 [join(root,"axis-preview.ts"),"3d48df054d028b8749bd03a16f34e9be6b6dbc9d8e1f142be01b6de643a91364",previewCollinearGridAxes],
] as const;
export const updates=new Map<string,string>();
export const plan=inputs.map(([file,before,transform])=>{
 const text=readFileSync(file,"utf8");
 assert.equal(hash(text),before,file);
 const after=transform(text);
 updates.set(file,after);
 return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after:hash(after),bytes:Buffer.byteLength(after)};
});

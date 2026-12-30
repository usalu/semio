import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {axisPath,geometryPath,withGridAxes,withGridContext} from "./ifc-grid-axes-overlay.ts";
const root=dirname(axisPath);
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-axes";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=new Map<string,string>();
export const plan=[{path:axisPath,transform:withGridAxes},{path:geometryPath,transform:withGridContext}].map(({path,transform})=>{
 const original=readFileSync(path,"utf8"),updated=transform(original);
 updates.set(path,updated);
 return {file:relative(process.cwd(),path).replaceAll("\\","/"),before:hash(original),after:hash(updated),bytes:Buffer.byteLength(updated)};
});

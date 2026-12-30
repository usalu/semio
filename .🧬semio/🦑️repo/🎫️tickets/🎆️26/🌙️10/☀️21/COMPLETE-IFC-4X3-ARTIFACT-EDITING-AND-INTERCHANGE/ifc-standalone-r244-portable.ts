/** 🔢 Stages earlier-edition German decimal entry with exact native export. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {localDecimalPanel,localDecimalScalar} from "./ifc-earlier-local-decimal-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-earlier-local-decimal";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const inputs=[
  ["earlier-property-panel.ts","c0fa02d0cab8907a18581e309cc2d09278d81771099141d5608a3092d8e77f94",localDecimalPanel],
  ["earlier-property-scalar-ui.ts","256c09ea7dd695d10e7cc32e40ff98ac3e476a74e716dd2fae3664f67143d30c",localDecimalScalar],
] as const;
export const updates=new Map<string,string>();
export const plan=inputs.map(([name,before,transform])=>{
  const path=join(root,name),source=readFileSync(path,"utf8");
  assert.equal(hash(source),before);
  const updated=transform(source);updates.set(path,updated);
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)};
});

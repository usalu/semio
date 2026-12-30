/** 🎛️ Stages keyboard focus continuity at IFC4.3 property pagination boundaries. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4x3-property-paging-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"1ddac6b48e6413ebd38c3f50b22274d07e72b0ecc7673e462f7192ef441cc477");
const start=source.indexOf("function settlePropertyIntent(");
const end=source.indexOf("function requestProperty(",start);
assert.ok(start>0&&end>start);
const replacement=`function settlePropertyIntent(accept: boolean): void {
  const intent = propertyIntent;
  propertyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const { origin, target } = intent;
  if (accept && validPropertyIntent(intent)) {
    if (typeof target === "number") {
      propertyPage = target;
      showProperties();
      if (origin instanceof HTMLButtonElement && origin.disabled) {
        propertySelector.focus();
        return;
      }
    } else {
      propertySelector.value = target;
      readProperty();
    }
  }
  if (origin.isConnected) origin.focus();
}
`;
const updated=source.slice(0,start)+replacement+source.slice(end);
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)}];

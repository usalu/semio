/** 🎚️ Stages IFC4.3 authoring language with the numeric draft. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4x3-local-decimal";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"c3fc06976b20a695d4a14edc6326b818a940108335928c3df9f80f7a1a5862b5");
let updated=source;
function replace(old:string,next:string) {
  assert.equal(updated.split(old).length,2,old);
  updated=updated.replace(old,()=>next);
}
replace("let locale: Locale | undefined;","let locale: Locale | undefined;\nlet propertyNumberLocale: Locale | undefined;\nlet propertyCreateValueLocale: Locale | undefined;");
replace("function reflectProperty(property: ScalarProperty | undefined): void {","function reflectProperty(property: ScalarProperty | undefined): void {\n  propertyNumberLocale = undefined;");
replace("propertyNumber.onpaste = event =>","propertyNumber.addEventListener(\"input\", () => {\n  if (model?.source.edition === \"IFC4X3_ADD2\") propertyNumberLocale = locale;\n});\npropertyCreateValue.addEventListener(\"input\", () => { propertyCreateValueLocale = locale; });\npropertyCreateForm.addEventListener(\"reset\", () => { propertyCreateValueLocale = undefined; });\n\npropertyNumber.onpaste = event =>");
replace("propertySetType.onchange = () => {","propertySetType.onchange = () => {\n  propertyNumberLocale = undefined;");
replace("const type = propertySetType.value, kind = unsetKinds[type], language = locale;","const type = propertySetType.value, kind = unsetKinds[type], language = propertyNumberLocale ?? locale;");
replace("  const language = locale;\n  void operate(\"applying\", async control => {\n    const scalar = editPropertyScalar(property, input, language);","  const language = propertyNumberLocale ?? locale;\n  void operate(\"applying\", async control => {\n    const scalar = editPropertyScalar(property, input, language);");
replace("  const language = locale;\n  const type = propertyCreateType.value;","  const language = propertyCreateValueLocale ?? locale;\n  const type = propertyCreateType.value;");
replace("      propertyCreateValue.value = \"\";","      propertyCreateValue.value = \"\";\n      propertyCreateValueLocale = undefined;");
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)}];

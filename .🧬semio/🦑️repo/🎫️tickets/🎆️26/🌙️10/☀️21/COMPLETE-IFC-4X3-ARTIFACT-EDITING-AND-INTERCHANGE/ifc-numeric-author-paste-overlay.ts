/** 📋 Extends the numeric paste guard to occurrence property creation. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=resolve(root,"app.ts"), properties=resolve(root,"properties.ts");
export const pins=new Map([
  [app,"68b10b15d1ec0ec680d827a2572269581060ac0a81510306c5610504b96ab3d7"],
  [properties,"6b8557783b7e74ed4edada20ced5746820b0e8d57cf7e58b5d6426cbf13a7dc1"],
]);
const replace=(s:string,before:string,after:string)=>{
  assert.equal(s.split(before).length,2,before);
  return s.replace(before,()=>after);
};
export function numericAuthorUpdates():Map<string,string>{
  const read=(file:string)=>{
    const source=readFileSync(file,"utf8");
    assert.equal(createHash("sha256").update(source).digest("hex"),pins.get(file));
    return source;
  };
  let application=replace(read(app),"inspectScalarProperties, propertyMeasureError,","inspectScalarProperties, numericPropertyInputLimit, propertyMeasureError,");
  const start=application.indexOf("propertyNumber.onpaste = event => {");
  const end=application.indexOf("propertyForm.onsubmit = event => {",start);
  assert.ok(start>=0&&end>start);
  application=application.slice(0,start)+`function guardNumericPropertyPaste(event: ClipboardEvent, field: HTMLInputElement, integer: boolean): void {
  if (!locale || field.readOnly || field.disabled || !event.clipboardData) return;
  const pasted = event.clipboardData.getData("text/plain");
  const start = field.selectionStart ?? 0;
  const end = field.selectionEnd ?? start;
  const width = field.value.length - (end - start) + pasted.length;
  const code = width > numericPropertyInputLimit ? "property.numeric-length" :
    /[\\r\\n]/u.test(pasted) ? (integer ? "property.integer" : "property.real") : undefined;
  if (!code) return;
  event.preventDefault();
  setStatus("error", propertyInputErrors.get(code)?.[locale]);
}

propertyNumber.onpaste = event => guardNumericPropertyPaste(event, propertyNumber, selectedProperty()?.kind === "integer");
propertyCreateValue.onpaste = event => {
  const type = propertyCreateType.value;
  if (type === "IFCINTEGER" || type === "IFCREAL") guardNumericPropertyPaste(event, propertyCreateValue, type === "IFCINTEGER");
};

`+application.slice(end);
  let scalars=replace(read(properties),"/** ✍️ Parse locale-aware text","export const numericPropertyInputLimit = 128;\n\n/** ✍️ Parse locale-aware text");
  scalars=replace(scalars,"if (trimmed.length > 128)","if (trimmed.length > numericPropertyInputLimit)");
  return new Map([[app,application],[properties,scalars]]);
}

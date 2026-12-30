import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts");
export const preimage="15238cdf6edf5dab44e85fffff22e3cfa2f4ab00ba4c0dcf740dd472dd5588f1";
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("unset owner anchor: "+a);return s.replace(a,b)}
export function unsetOwner(s:string){
s=replace(s,'type PropertyKind = "text" | "integer" | "real" | "boolean";','type PropertyKind = "text" | "integer" | "real" | "boolean" | "unset";');
s=replace(s,'    if (field.index < 0 || nominal?.kind !== "typedValue" || nominal.value.items.length !== 1) return;','    if (field.index >= 0 && nominal?.kind === "unset") return { index: field.index, value: nominal, type: "", kind: "unset" as const };\n    if (field.index < 0 || nominal?.kind !== "typedValue" || nominal.value.items.length !== 1) return;');
s=replace(s,'  if (kind === "text") return text(value);','  if (kind === "unset") return value?.kind === "unset" ? "" : undefined;\n  if (kind === "text") return text(value);');
s=replace(s,'  if (property.kind === "text") return { kind: "string", value: input };','  if (property.kind === "unset") throw Error("property.type");\n  if (property.kind === "text") return { kind: "string", value: input };');
return s;
}
export function register(){const source=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(source).digest("hex")!==preimage)throw Error("unset owner preimage changed");const contents=unsetOwner(source);plugin({name:"unset-owner",setup(build){const filter=new RegExp("^"+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(sourceFile)}));}})}

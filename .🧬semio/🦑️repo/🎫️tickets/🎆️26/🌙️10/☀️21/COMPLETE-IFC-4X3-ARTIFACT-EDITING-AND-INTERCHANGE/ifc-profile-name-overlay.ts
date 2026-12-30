import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/material-inspector.ts");
export const preimage="c98d9bdc2116fd22d1423fa8362a144e82c4333cbde672fc544484da433aa7ec";
export function profileName(input:string){const a='    result.name = stringValue(declaredField(entity, "NAME").value) ?? stringValue(declaredField(entity, "LAYERSETNAME").value);', b='    result.name = stringValue(declaredField(entity, "NAME").value) ?? stringValue(declaredField(entity, "LAYERSETNAME").value) ?? (ifcIsSubtype(entity.name, "IFCPROFILEDEF") ? stringValue(declaredField(entity, "PROFILENAME").value) : undefined);';if(input.split(a).length!==2)throw Error("profile name anchor");return input.replace(a,b)}
export function register(){const input=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("material inspector preimage changed");const contents=profileName(input);plugin({name:"material-profile-name",setup(build){build.onLoad({filter:/material-inspector[.]ts$/},({path})=>resolve(path)===sourceFile?{contents,loader:"ts",resolveDir:dirname(sourceFile)}:undefined)}})}

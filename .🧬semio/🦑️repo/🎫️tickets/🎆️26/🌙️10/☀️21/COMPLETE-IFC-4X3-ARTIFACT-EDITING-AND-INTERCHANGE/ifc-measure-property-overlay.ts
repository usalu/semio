import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts");
export const preimage="8894688c1585eee9dc980af05a53cf43259f0709f1f34b3fa2b6477674f357c0";
export function measurePropertySource(input:string):string{const a='  ["IFCLENGTHMEASURE", "real"], ["IFCPOSITIVELENGTHMEASURE", "real"], ["IFCAREAMEASURE", "real"], ["IFCVOLUMEMEASURE", "real"],';if(input.split(a).length!==2)throw Error("Measure property anchor changed");return input.replace(a,a+'\n  ["IFCMASSMEASURE", "real"], ["IFCTIMEMEASURE", "real"],');}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Measure property preimage changed");const content=measurePropertySource(before);plugin({name:"measure-property",setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents:content,loader:"ts",resolveDir:dirname(sourceFile)}));}});}

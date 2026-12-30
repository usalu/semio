/** 🧭 Retains a constant edge normal when a seam coordinate has another authored normal. */
import {readFileSync} from "node:fs";import {createHash} from "node:crypto";import {resolve} from "node:path";
export const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/triangulated.ts");
export function seamNormalSource(source:string):string {const a="const candidate=variants.find(row=>equal(row.normal,wanted));if(!candidate)return;",b="const candidate=variants.find(row=>equal(row.normal,wanted))??(this.normalIndices?{...variants[0]!,raw:raws[0]!,normal:wanted}:undefined);if(!candidate)return;";if(source.split(a).length!==2)throw Error("seam normal anchor");return source.replace(a,b);}
export const preimage="9dba2fe75bffaa8050225f90778c5922666008f78b5b1b619362e3001166b959";
export function update(){const input=readFileSync(file,"utf8");if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("seam source changed");return seamNormalSource(input);}
export const candidate=update();

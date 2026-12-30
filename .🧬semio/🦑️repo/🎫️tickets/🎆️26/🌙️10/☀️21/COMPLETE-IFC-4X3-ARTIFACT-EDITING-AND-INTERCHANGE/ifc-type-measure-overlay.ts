import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="569623e5312e714febc0888776cafbbc6f4e4773fa127c626e07158d5c214592";
export function typeMeasureSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("Type measurement anchor: "+a.slice(0,100));input=input.replace(a,b);};
 rep('return scale !== undefined && Number.isFinite(scale) && scale > 0 && !model?.typePreview && !!placedPreview(model)?.meshes.length;','return scale !== undefined && Number.isFinite(scale) && scale > 0 && !!(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;');
 rep('if (measuring && view === placedPreview(model) && !model?.typePreview) drawMeasurement','if (measuring && view === (model?.typePreview?.view ?? placedPreview(model))) drawMeasurement');
 rep('shown?.view === placedPreview(model) && !model?.typePreview &&','shown?.view === (isMeasure ? model?.typePreview?.view ?? placedPreview(model) : placedPreview(model)) && (isMeasure || !model?.typePreview) &&');
 rep('  current.typePreview = undefined;\n  const { enabled, axis, side, offset } = preview.placedSection;','  current.typePreview = undefined;\n  resetMeasurement(true);\n  const { enabled, axis, side, offset } = preview.placedSection;');
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Type measurement preimage changed");const content=typeMeasureSource(before);plugin({name:"type-measure",setup(build){build.onLoad({filter:/app[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}

/** 🧱 Reject noncanonical or signed-underflow worker layer values. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {typeLayerEdition} from "./ifc4-type-layer-ui.ts";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts"),ordinary=readFileSync(path,"utf8"),source=process.env.IFC4_TYPE_LAYER_OVERLAY==="1"?typeLayerEdition(ordinary):ordinary,a=source.indexOf("export type EditionLayerUsage"),b=source.indexOf("function validLayer2",a),c=source.indexOf("type EditionLayerSet",b),d=source.indexOf("export type EditionPreview",c);if([a,b,c,d].some(x=>x<0))throw Error("layer validation extraction");const js=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(a,b)+source.slice(c,d)),{validLayerUsage,validTypeLayerSet}=new Function(js+"\nreturn {validLayerUsage,validTypeLayerSet};")();
test("worker layer strings are canonical and cannot hide a negative underflow",()=>{
 for(const [text,accepted] of [["0",true],["0.0125",true],["1e+21",true],["-0",false],["-1e-400",false],["1e-400",false],["0.0",false],["00",false]] as const){const layers=[{id:38n,material:8n,name:"Plasterboard",thickness:text}],set={id:40n,unit:"m",layers},usage={id:100n,set:40n,direction:"AXIS3",sense:"NEGATIVE",offset:"0",unit:"m",layers};expect(validTypeLayerSet(set),text).toBe(accepted);expect(validLayerUsage(usage,100n),text).toBe(accepted)}
});

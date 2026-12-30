import { test, expect } from "bun:test";
import fixture from "./photo-media-mutation.json";
const batch=await Bun.file(import.meta.dir+"/photo-media-mutation-batch.py").text();
const pick=(path:string)=>{const start=`put(leaf/"${path}",'''`;const a=batch.indexOf(start);if(a<0) throw Error(path);const x=a+start.length;const y=batch.indexOf("''')",x);if(y<0)throw Error(path);return batch.slice(x,y);};
const source=process.cwd()+"/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📚️catalog/🧱️object/🟦️.ts";
const {normalizedImage,same}=await import(source);
(globalThis as any).__photoMediaOracle={normalizedImage,same};
const load=async(code:string)=>{const clean=code.replace(/^import .*;\n/gm,"").replace("export function diff(","const {normalizedImage,same} = (globalThis as any).__photoMediaOracle;\nexport function diff(");const js=new Bun.Transpiler({loader:"ts"}).transformSync(clean);return import("data:text/javascript;base64,"+Buffer.from(js).toString("base64"));};
const {diff}=await load(pick("🔺️diff/🟦️.ts"));const {inverse}=await load(pick("↩️inverse/🟦️.ts"));
test("staged mutation emits sparse media delta and exact pre-state inverse",()=>{
 const photo={id:fixture.imageId,caption:fixture.caption,camera:fixture.camera,...fixture.before};const base={stockExtra:[{id:fixture.objectId,images:[photo]}]};const payload={objectId:fixture.objectId,imageId:fixture.imageId,...fixture.after};
 const got=diff(payload,base);expect(got.stockExtra.modified[0].patch.images.modified[0]).toEqual({id:fixture.imageId,patch:{imageMedia:fixture.after}});
 expect(inverse(payload,base)).toEqual([{mutation:"changeImageMedia",objectId:fixture.objectId,imageId:fixture.imageId,...fixture.before}]);
 expect(diff({...payload,...fixture.before},base)).toEqual({});expect(diff({...payload,width:0},base)).toEqual({});expect(diff({...payload,imageId:"absent"},base)).toEqual({});
});

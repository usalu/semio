/** 🖼️ Measure uncached planar detail frame and SVG generation without React or the DOM. */
import { drawings, files, load } from "../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts";
const {figureFrame,inlineSvg} = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts");

for (const sample of process.argv.slice(2)) {
  const [slug,style,scale,pose,viewpoint] = sample.split("/");
  const {loaded} = await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT,undefined,new Set([slug]));
  const entry = loaded.find(({asset})=>asset.id===slug);
  const {styling} = (await drawings(entry)).find(({id})=>id===style);
  const options = {view:"light-solid",style,styling,scale:{denominator:Number(scale)},language:"en",viewpoint};
  const values = [];
  for (let i=0;i<6;i++) {
    const asset = {...entry.asset};
    const start = performance.now();
    const {scene} = figureFrame(asset,{kind:"pose",pose},options);
    const markup = inlineSvg(scene);
    const elapsed = performance.now()-start;
    if (!markup.length) throw Error(sample);
    if (i) values.push(elapsed);
  }
  console.log(sample,values.sort((a,b)=>a-b));
}

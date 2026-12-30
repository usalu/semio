/** ⏱️ Sample depth order of turned views, separately from pose evaluation. */
import { VIEWS, drawings, evaluate, files, itemsOf, load } from "../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts";

const { depthOrder } = await load("🎨️depiction/🧊️depth/🟦️.ts");
const { turnedBone } = await load("🧮️evaluation/🟦️.ts");
const vector = ({x,y,z}) => [x,y,z];
function turned(state,view,items) {
  return items.some(({shape}) => {
    const frame = state.bones[shape.bone]?.frame;
    if (!frame || shape.role === "ground") return false;
    return turnedBone(state.asset,shape.bone,{u:vector(frame.u),v:vector(frame.v),w:vector(frame.w)},view);
  });
}
function report(list) {
  list.sort((a,b) => a.ms - b.ms);
  console.log(list.length, ...[0.5,0.95,1].map(p => list[Math.ceil(p*list.length)-1]));
}
for (const slug of ["reclaimed-cast-iron-bathtub","person-pushing-bicycle"]) {
  const { loaded } = await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT,undefined,new Set([slug]));
  const entry = loaded.find(({asset}) => asset.id === slug);
  const variants = await drawings(entry);
  const views = [], states = [];
  for (const { id, styling } of variants) {
    for (const denominator of [50,100,200,500]) {
      for (const { id: pose } of entry.asset.poses) {
        const name = [id,denominator,pose].join("/");
        const start = performance.now();
        const state = evaluate(entry.asset,{kind:"pose",pose},{kind:"scale",scale:{denominator}},styling);
        const ms = performance.now() - start;
        let included = false;
        for (const view of VIEWS) {
          const items = itemsOf(state,view);
          if (!turned(state,view,items)) continue;
          included = true;
          const values = [];
          for (let run=0;run<3;run++) {
            const begin = performance.now();
            depthOrder(state,view,items);
            values.push(performance.now()-begin);
          }
          values.sort((a,b)=>a-b);
          views.push({name:name+"/"+view, ms:values[1], max:values[2]});
        }
        if (included) states.push({name,ms});
      }
    }
    console.log(slug,id,views.length);
  }
  report(views);
  report(states);
  console.log(views.sort((a,b)=>b.max-a.max)[0]);
}

/** 🧪️ Counts the source-defined flat-tree comparisons before the no-op stack plan. */
import assert from "node:assert/strict";
for(const size of [48,192,768]){
 const layers=Array.from({length:size},(_,i)=>`layer-${i}`),ids=[...layers];let selection=0,locks=0,locations=0;
 const selected=layers.filter(layer=>ids.some(id=>{selection++;return id===layer;}));
 for(const layer of selected){for(const candidate of layers){locks++;if(candidate===layer)break;}}
 for(const layer of selected){for(const candidate of layers){locations++;if(candidate===layer)break;}}
 const triangle=size*(size+1)/2;assert.deepEqual(selected,layers);assert.equal(selection,triangle);assert.equal(locks,triangle);assert.equal(locations,triangle);
 console.log(JSON.stringify({size,selection,locks,locations,total:selection+locks+locations}));
}

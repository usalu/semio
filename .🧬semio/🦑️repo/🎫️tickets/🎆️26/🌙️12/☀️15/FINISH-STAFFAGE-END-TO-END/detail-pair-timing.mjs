/** ⏱️ Measure a fresh detail pose's anchor and visible scene. */
import { drawings, files, load } from '../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts';
const { depictionOptions, evaluateState, sceneOf, sceneExtent, figureFrame, inlineSvg } = await load('../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts');

for (const pose of ['parking-raises-wheel','parking-settles']) {
 const {loaded}=await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT,undefined,new Set(['person-pushing-bicycle'])); const entry=loaded[0]; const styling=(await drawings(entry)).find(x=>x.id==='realistic').styling;
 const times=[];
 for(let i=0;i<12;i++){const asset={...entry.asset}; const query={kind:'pose',pose}; const request={view:'light-solid',style:'realistic',styling,scale:{denominator:50},language:'en',viewpoint:'front'};const start=performance.now(); const state=evaluateState(asset,query,undefined,styling); const base=sceneExtent(sceneOf(state,depictionOptions({...request,view:'dark-line'}))); const active=sceneExtent(sceneOf(state,depictionOptions(request))); const {scene}=figureFrame(asset,query,request);inlineSvg(scene);const ms=performance.now()-start;if(i>=2)times.push(ms);if(!base||!active)throw Error('window');}console.log(pose, times.sort((a,b)=>a-b));
}

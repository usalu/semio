/** 🧪️ Compare the cached viewer scenes with independently prepared scenes. */
import assert from 'node:assert/strict';
import { drawings, files, load } from '../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts';
const { depictionOptions, evaluateState, sceneOf }=await load('../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts');
const { depict }=await load('🎨️depiction/🟦️.ts');
let count=0;
for(const slug of ['person-pushing-bicycle','reclaimed-cast-iron-bathtub']){const {loaded}=await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT,undefined,new Set([slug]));const asset=loaded[0].asset;const styles=await drawings(loaded[0]);for(const style of ['realistic','retro']){const styling=styles.find(x=>x.id===style)?.styling;if(style!=='realistic'&&!styling)continue;for(const viewpoint of ['elevation','front','plan'])for(const scale of [50,100,200,500]){const selector={kind:'scale',scale:{denominator:scale}};const state=evaluateState(asset,{kind:'pose',pose:asset.presentation.defaultPose},selector,styling);for(const view of ['dark-line','light-solid','light-line','dark-solid']){const options=depictionOptions({view,style,scale:{denominator:scale},language:'en',viewpoint});assert.deepEqual(sceneOf(state,options),depict(state,options));count++}}}}console.log('Exact independent scene parity:',count);

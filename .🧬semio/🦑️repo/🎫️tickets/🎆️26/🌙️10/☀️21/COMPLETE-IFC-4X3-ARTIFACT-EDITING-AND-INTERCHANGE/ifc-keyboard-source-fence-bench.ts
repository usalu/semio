/** ⏱️ Measures bounded ownership sealing without browser or source changes. */
import assert from 'node:assert/strict';
import {sealViewSources} from './ifc-keyboard-source-fence.ts';
const rows=[];for(let run=0;run<8;run++){const positions=Array.from({length:6144},(_,i)=>[i,0,0]),indices=Array.from({length:6144},(_,i)=>i),view={meshes:[{positions,indices}]},g=sealViewSources(view),start=performance.now();let max=0,steps=0,r;do{const before=performance.now();r=g.next();max=Math.max(max,performance.now()-before);if(!r.done)steps++}while(!r.done);assert.equal(r.value,true);rows.push({totalMs:performance.now()-start,maxStepMs:max,yields:steps})}console.log(JSON.stringify({vertices:6144,indices:6144,meshes:1,rows}));

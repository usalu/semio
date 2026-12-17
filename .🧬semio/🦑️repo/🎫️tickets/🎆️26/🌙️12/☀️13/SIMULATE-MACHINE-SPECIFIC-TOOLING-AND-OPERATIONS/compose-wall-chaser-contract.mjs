import assert from 'node:assert/strict';
const files=new Map(),orig=new Map();globalThis.wallChaserPrefix=files;for(const name of ['wire','records','catalogue']){const {plannedEdits}=await import('./stage-wall-chaser-'+name+'.mjs');for(const [p,b,a] of plannedEdits){if(!orig.has(p))orig.set(p,b);assert.deepEqual(files.get(p)??b,b,p);files.set(p,a)}}
export const plannedEdits=[...files].map(([p,a])=>[p,orig.get(p),a]);console.log('Wall chaser contract/catalogue dry-composed: '+files.size+' paths.');

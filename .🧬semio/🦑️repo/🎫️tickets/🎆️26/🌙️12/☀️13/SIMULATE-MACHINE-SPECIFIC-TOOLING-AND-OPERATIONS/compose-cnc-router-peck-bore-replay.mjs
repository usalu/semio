import assert from 'node:assert/strict';
const base=(await import('./compose-cnc-router-peck-bore-archive.mjs')).plannedEdits,first=new Map(base.map(([p,b])=>[p,b])),prefix=new Map(base.map(([p,,a])=>[p,a]));globalThis.cncPeckPrefix=prefix;
for(const name of ['replay','replay-law']){const layer=(await import('./stage-cnc-router-peck-bore-'+name+'.mjs')).plannedEdits;for(const [p,b,a] of layer){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,p);else first.set(p,b);prefix.set(p,a)}}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);assert(!Bun.argv.includes('--apply'));console.log('CNC peck archive and exact replay staged across '+plannedEdits.length+' guarded paths.');

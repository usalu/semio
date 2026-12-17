import assert from 'node:assert/strict';
const base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/',fixture=JSON.parse(await Bun.file(base+'🧪️tests/🧫️fixtures/🔣️.json').text()),count=Object.keys(fixture.tableWidths).length;
let initial=new Map(globalThis.cncRouterSlotPredecessorPrefix??[]);if(initial.size===0&&count===115){const {plannedEdits}=await import('./compose-wood-screw-gun-archive.mjs');initial=new Map(plannedEdits.map(([p,,a])=>[p,a]));}else assert(initial.size>0||count===117,'requires mounted Floor and staged or mounted Screw');const files=new Map(initial);globalThis.cncRouterSlotPrefix=files;
for(const name of ['wire','sqlite']){const {plannedEdits}=await import('./stage-cnc-router-slot-'+name+'.mjs');for(const [p,b,a] of plannedEdits){assert.deepEqual(files.get(p)??b,b,p);files.set(p,a)}}
export const previewEntries=[...files];console.log('CNC slot wire and six SQLite paths composed over Screw.');

import assert from 'node:assert/strict';
const files=new Map(),orig=new Map();globalThis.biscuitPrefix=files;
for(const name of ['wire','records','semantic','sqlite','sqlite-native-test']){const {plannedEdits}=await import('./stage-biscuit-'+name+'.mjs');for(const [p,b,a] of plannedEdits){if(!orig.has(p))orig.set(p,b);assert.equal(files.get(p)??b,b,p);files.set(p,a)}}
for(const [p,a] of files)if(p.endsWith('.rs')){const r=Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(a),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+' '+r.stderr.toString())}
export const plannedEdits=[...files].map(([p,a])=>[p,orig.get(p),a]);console.log('Biscuit-only archive composed on mounted Grinder: '+files.size+' paths.');

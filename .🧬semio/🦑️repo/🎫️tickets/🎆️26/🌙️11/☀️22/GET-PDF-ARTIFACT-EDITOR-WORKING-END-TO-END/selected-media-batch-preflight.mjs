import fs from 'node:fs';
import assert from 'node:assert/strict';
const root=new URL('.',import.meta.url),worker=fs.readFileSync(new URL('selected-media-actor-worker-anchors.mjs',root),'utf8'),handoff=fs.readFileSync(new URL('selected-media-handoff-anchors.mjs',root),'utf8');
const contract=fs.readFileSync('🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts','utf8');
for(const [name,text,needles] of [['worker',worker,['commandCount: 1','sameHandle','16_384','selectedMediaFrame','4096']],['handoff',handoff,['selected-media-export','selectedMediaFrame','16384','takeMediaExportChunk']],['contract',contract,['chunkBytes: 4096','maximumOutstandingChunks: 32_768']]])for(const needle of needles)assert.ok(text.includes(needle),name+': missing '+needle);
console.log('existing staged single-frame, handle and page-cap assumptions matched; no batch authority inferred');

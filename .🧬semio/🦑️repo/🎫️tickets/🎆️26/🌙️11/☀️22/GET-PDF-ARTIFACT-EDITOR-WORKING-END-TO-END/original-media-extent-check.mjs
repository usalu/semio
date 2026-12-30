import { strict as assert } from 'node:assert';
import { readFile } from 'node:fs/promises';
import { originalMediaRequest, originalMediaCrossing, readOriginalMediaAck } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts';
const cases=JSON.parse(await readFile(new URL('./original-media-extent-cases.json',import.meta.url)));const loan={operationId:'ffffffffffffffff',generation:'8000000000000001',instanceId:7,documentId:'pdf',baseRevision:'a'.repeat(64)},request=originalMediaRequest({loan,kind:1,maximumFileBytes:8388608},7),frame={kind:'cancel',loan};
const values={zero:0,'minus-zero':-0,fixture:657152,maximum:8388608,over:8388609,fraction:1.5,nan:NaN,infinity:Infinity,negative:-1,unsafe:Number.MAX_SAFE_INTEGER+1};
for(const c of cases){const call=()=>originalMediaCrossing(request,9007199254740993n,18446744073709551615n,values[c.value],frame);if(c.valid){let x=call();assert.equal(x.identity.extent,values[c.value],c.name);assert.equal(x.identity.seq,18446744073709551615n)}else assert.throws(call,undefined,c.name)}
const neg=originalMediaCrossing(request,1n,2n,-0,frame);assert.equal(readOriginalMediaAck({tag:'original-media-ack',val:{...neg.identity,extent:0,result:'accepted'}},neg.identity),'accepted');
console.log('Actual original-media control extent: '+cases.length+' cases passed');

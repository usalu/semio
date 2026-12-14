import {test,expect} from 'bun:test';
import {blake3} from '@noble/hashes/blake3.js';
import rows from './🔣️checksum-origin.json';
import {runtimeCargoConsumedInputsV1} from '../🔎️verification/🟦️.ts';

test('consumed checksums resolve against the authenticated original workspace',()=>{
 for(const row of rows){const bytes=Buffer.from(row.bytes),digest=Buffer.from(blake3(bytes)).toString('hex'),unit={inputs:[{path:row.source,kind:'file' as 'file'|'directory'}],depInfo:[{path:'dep-info',sha256:'0'.repeat(64),sources:[] as string[],baseDirectory:row.base,checksums:[{path:row.checksum,blake3:row.id==='wrong-checksum'?'0'.repeat(64):digest,length:bytes.length}]}]};expect(runtimeCargoConsumedInputsV1(unit,()=>bytes,row.origin).length===0,row.id).toBe(row.valid);}
});

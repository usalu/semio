import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {overlayPlugin,worker} from './ifc-earlier-logical-overlay.ts';
const result=await Bun.build({entrypoints:[worker],target:'browser',format:'esm',write:false,plugins:[overlayPlugin()]});
assert.equal(result.success,true,result.logs.map(String).join('\n'));
const bytes=Buffer.from(await result.outputs[0]!.arrayBuffer()),path=resolve(import.meta.dirname,'🗑️generated/ifc-earlier-logical-worker.js');
await writeFile(path,bytes);console.log(JSON.stringify({path,bytes:bytes.length,sha256:createHash('sha256').update(bytes).digest('hex')}));

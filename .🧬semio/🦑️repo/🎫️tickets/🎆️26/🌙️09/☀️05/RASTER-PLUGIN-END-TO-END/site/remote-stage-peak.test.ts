import { test, expect, mock } from 'bun:test';
import { mkdtempSync, writeFileSync, mkdirSync, rmSync, truncateSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Database } from 'bun:sqlite';
import vectors from './remote-stage-peak.json';
const calls: any[] = [];
mock.module('../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts', () => ({ offloadModeV1: () => 'finals', offloadCommandV1: async (input: any) => { calls.push(input); return {kind:'local'}; } }));
const { optimizeStageRemoteV1, transpileStageRemoteV1, remoteStagePeakMegabytesV1 } = await import('../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts');

test('remote post-link requests carry the same predicted peak as local admission', async () => {
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), 'stage-peak-'));
 try {
  const wasm=join(root,'input.wasm'); writeFileSync(wasm, Uint8Array.of(0,97,115,109,1,0,0,0));
  const core=join(root,'core.wasm'); writeFileSync(core, ''); truncateSync(core, 181558211);
  const output=join(root,'out'); mkdirSync(output); const predicted: any[] = [];
  const work:any={repoRoot:root,work:root,environment:{},cache:{root},target:{packageName:'example'},deliverable:{wasm,profile:'release'},memory:{predict:(r:any)=>{predicted.push(r);return vectors.cases.find(v=>v.stage===r.stage)!.predictedBytes;}}};
  const db=new Database(':memory:');
  for(const row of vectors.cases){
   const oracle=(db.query('select cast((? + 1048575) / 1048576 as integer) as n').get(row.predictedBytes) as any).n;
   expect(oracle).toBe(row.megabytes);
   if(row.stage==='optimize') await optimizeStageRemoteV1(work,core,'a'.repeat(64),['-Oz'])(output,new AbortController().signal);
   else await transpileStageRemoteV1(work,'/tool','b'.repeat(64))(output,new AbortController().signal);
   expect(calls.at(-1).peakMegabytes).toBe(oracle);
   expect(calls.at(-1).tool.digest).toBe((row.stage === 'optimize' ? 'a' : 'b').repeat(64));
   expect(predicted.at(-1)).toEqual({component:'example',stage:row.stage,inputBytes:row.inputBytes});
  } db.close();
 } finally { rmSync(root,{recursive:true,force:true}); }
});

test('no ledger uses canonical cold estimate', async () => {
 const { stageMemoryBytesV1 } = await import('../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts');
 const work:any={target:{packageName:'example'}}; const size=181558211;
 expect(remoteStagePeakMegabytesV1(work,'optimize',size)).toBe(Math.ceil(stageMemoryBytesV1('optimize',size)/1048576));
});

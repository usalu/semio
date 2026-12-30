import {test, expect} from 'bun:test';
import cases from './page-export-progress-cases.json';
import {beginSpawnedJobV1, cancelSpawnedJobV1, resetSpawnedJobsForTestsV1, spawnedJobsSnapshotV1} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/💼️job-ledger/🟦️.ts';
function wire(row: number[] | string): Uint8Array {
  const b = new Uint8Array(row === 'short' ? 15 : row === 'trailing' ? 17 : 16);
  b.set([83,80,71,49]);
  if (typeof row !== 'string') { b[4]=row[0]; const d=new DataView(b.buffer);d.setUint32(8,row[1],true);d.setUint32(12,row[2],true); }
  if(row==='bad-magic') b[0]=0;if(row==='reserved') b[5]=1;return b;
}
test('schema corpus and owned cancellation', () => {
  for(const sample of cases){resetSpawnedJobsForTestsV1();const entry=beginSpawnedJobV1({key:'a',pluginId:'p',actorId:'a',instanceId:1,job:1n,kind:'pdf',startedAtMs:0,cancel:()=>{}});
    for(let i=0;i<sample.records.length;i++){const value=sample.records[i];const accepted=value==='cancel' ? (cancelSpawnedJobV1('a'), false) : entry.progress(wire(value));expect(accepted).toBe(sample.accepted[i]);}
    entry.end(); entry.progress(wire([1,0,2]));expect(spawnedJobsSnapshotV1()).toHaveLength(0);
  }
});

test('coalesced publication and replaced-owner fencing', async () => {
  resetSpawnedJobsForTestsV1();const input={key:'a',pluginId:'p',actorId:'a',instanceId:1,job:1n,kind:'pdf',startedAtMs:0,cancel:()=>{}};
  const first=beginSpawnedJobV1(input), duplicate=beginSpawnedJobV1(input);
  expect(duplicate.progress(wire([1,0,2]))).toBe(false);
  expect(first.progress(wire([1,0,2]))).toBe(true);
  expect(first.progress(wire([2,0,2]))).toBe(true);
  await Bun.sleep(300);
  expect(spawnedJobsSnapshotV1()[0].pageExport).toEqual({phase:'encode',completedPages:0,totalPages:2});
  first.end();const next=beginSpawnedJobV1(input);
  expect(first.progress(wire([3,2,2]))).toBe(false);
  expect(duplicate.progress(wire([3,2,2]))).toBe(false);
  expect(next.progress(wire([1,0,2]))).toBe(true);
  cancelSpawnedJobV1('a');expect(next.progress(wire([2,0,2]))).toBe(false);next.end();
});

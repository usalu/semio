import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import Ajv from 'ajv';
import { MountReceiver } from './bim-mount-receiver';

const dir = new URL('./🗑️generated/bim-action-paint-stage/', import.meta.url);
const review = JSON.parse(readFileSync(new URL('review.json', dir), 'utf8'));
const receipt = JSON.parse(readFileSync(new URL('./🗑️generated/bim-candidate-source.json', import.meta.url), 'utf8'));
const change = review.changes[0];
let source = readFileSync(new URL(change.after, dir), 'utf8');
source = 'const SEGMENTED_DOWNLOAD_CONTRACT = {chunkBytes: 4096};\n' + source.split('\n').filter(line => !line.startsWith('import ') && !line.startsWith('export {') && !line.startsWith('export type {')).join('\n');
const js = new Bun.Transpiler({loader:'ts',target:'bun'}).transformSync(source);
const api = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));
const action = {kind:'browser-actor-action',scope:{spaceId:'space',documentId:'doc'},verifiedSurfaceId:'surface',appChannelVersion:api.BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:'1',instanceId:1,surfaceRevision:1,actionSequence:1,payload:{kind:'ui-intent',bytes:[1]}};
const schema = JSON.parse(readFileSync(new URL('./bim-action-paint.schema.json', import.meta.url), 'utf8'));
const vectors = JSON.parse(readFileSync(new URL('./bim-action-paint.vectors.json', import.meta.url), 'utf8')).cases;

test('schema and staged exact action parser agree on language-neutral vectors', () => {
  const validate = new Ajv().compile(schema);
  expect(api.parseBrowserActorActionRequestV1(action)).toEqual(action);
  for (const row of vectors) {
    expect(validate(row.value)).toBe(row.valid);
    if (row.valid) expect(api.parseBrowserActorActionRequestV1({...action,originalPaint:row.value}).originalPaint).toEqual(row.value);
    else expect(() => api.parseBrowserActorActionRequestV1({...action,originalPaint:row.value})).toThrow();
  }
  expect(() => api.parseBrowserActorActionRequestV1({...action,unknown:true})).toThrow();
});

test('the queued original paint cannot be rebound to a later same-ID mount', async () => {
  const receiver = new MountReceiver('s', async () => {});
  const first = {session:'s',sequence:1,type:'mount' as const,windowId:'outline',kind:'outline',incarnation:'first'};
  await receiver.receive(first);
  expect(receiver.paint(first, 7)).toBe(true);
  const queued = api.parseBrowserActorActionRequestV1({...action,originalPaint:{mount:first,revision:7}});
  await receiver.receive({...first,sequence:2,type:'close'});
  const second = {...first,sequence:3,incarnation:'second'};
  await receiver.receive(second);
  expect(receiver.paint(second, 7)).toBe(true);
  expect(receiver.admits(queued.originalPaint.mount, queued.originalPaint.revision)).toBe(false);
  expect(receiver.admits(second, 7)).toBe(true);
  expect(queued.originalPaint.mount).toEqual(first);
});

import { expect, test } from 'bun:test';
import { existsSync, readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join } from 'node:path';

const directory = new URL('./🗑️generated/bim-mount-worker-frozen-stage/', import.meta.url);
const digest = (value: string | Buffer) => createHash('sha256').update(value).digest('hex');
type Change = { path: string; before: string | null; after: string };
const reviewBytes = readFileSync(new URL('review.json', directory));
const review = JSON.parse(reviewBytes.toString('utf8')) as {
  baseProductReviewSha256: string;
  changes: Change[];
};
const get = (path: string) => {
  const change = review.changes.find(row => row.path.endsWith(path));
  expect(change).toBeDefined();
  const content = readFileSync(new URL(change!.after, directory), 'utf8');
  expect(digest(content)).toBe(change!.after);
  return content;
};

test('pinned stage installs an explicitly disabled Worker ingress', () => {
  const route = get('🏪️store/👷️worker/🟦️.ts');
  expect(route).toContain('const MOUNT_AUTHORITY_ENABLED = false;');
  expect(route).toContain('case "browser-actor-mount-transition":');
  expect(route).toContain('if (!MOUNT_AUTHORITY_ENABLED) break;');
  expect(route).toContain('current.browserActorReservation === reservation');
  expect(route).toContain('current?.openClientInstanceId === request.clientInstanceId');
  const state = get('🧷️actor-reservation/🗃️state/🟦️.ts');
  expect(state).toContain('this.mountOwnerChild !== child');
  expect(state).toContain('this.generation.toString() !== request.activationGeneration');
  expect(state).toContain('throw Error("mount settlement unavailable")');
  expect(state).toContain('this.observedWindows.get(request.transition.windowId) !== request.transition.kind');
  const wire = get('🧱️worker-wire/🟦️.ts');
  expect(wire).toContain('parseMountMessageV1(parsed, "browser-actor-mount-transition")');
  expect(wire).toContain('parseMountMessageV1(parsed, "browser-actor-mount-transition-ack")');
});

test('staged wire parser rejects malformed owner and event', async () => {
  const source = get('🧱️worker-wire/🪟️mount/🟦️.ts');
  const js = new Bun.Transpiler({ loader: 'ts', target: 'bun' }).transformSync(source);
  const api = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));
  const transition = { session: 's', sequence: 1, type: 'mount', windowId: 'w', kind: 'k', incarnation: 'i' };
  const request = { kind: 'browser-actor-mount-transition', scope: {spaceId:'s',documentId:'d'}, clientInstanceId:'c', activationGeneration:'1', transition };
  expect(api.parseMountMessageV1(request, request.kind)).toEqual(request);
  for (const bad of [{...request, activationGeneration:'0'}, {...request, activationGeneration:'18446744073709551616'}, {...request, clientInstanceId:''}, {...request, transition:{...transition, sequence:0}}, {...request, transition:{...transition, extra:true}}, {...request, scope:{spaceId:'s',documentId:'d',extra:true}}]) expect(() => api.parseMountMessageV1(bad, request.kind)).toThrow();
});

test('stage binds each retained host input and the selected product review', () => {
  expect(digest(reviewBytes)).toBe('cd209611d85c809d17ac4ddecd9ba38406d954df89be3f64354ff8e6bc6658ef');
  const retained = readFileSync(new URL('../bim-candidate-source.json', directory));
  expect(digest(retained)).toBe('406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d');
  const { root } = JSON.parse(retained.toString('utf8'));
  const base = readFileSync(new URL('../schedule-outline-document-product/review.json', directory));
  expect(digest(base)).toBe(review.baseProductReviewSha256);
  expect(JSON.parse(base.toString()).changes).toHaveLength(144);
  for (const change of review.changes) {
    const source = join(root, change.path);
    expect(digest(readFileSync(new URL(change.after, directory)))).toBe(change.after);
    if (change.before === null) expect(existsSync(source)).toBe(false);
    else expect(digest(readFileSync(source))).toBe(change.before);
  }
});

test('the staged receiver revokes immediately, then acknowledges only on settlement', async () => {
  const source = get('🧱️worker-wire/🪟️mount/🟦️.ts');
  const js = new Bun.Transpiler({ loader: 'ts', target: 'bun' }).transformSync(source);
  const api = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));
  let resolve!: () => void;
  const authority = new api.MountReceiver('s', async () => new Promise<void>(r => { resolve = r; }));
  const first = { session:'s',sequence:1,type:'mount',windowId:'w',kind:'k',incarnation:'i' };
  const close = { ...first,sequence:2,type:'close' };
  await authority.receive(first);
  expect(authority.paint(first, 1)).toBe(true);
  const pending = authority.receive(close);
  await Promise.resolve();
  expect(authority.admits(first, 1)).toBe(false);
  let acknowledged = false;
  void pending.then(() => { acknowledged = true; });
  await Promise.resolve();
  expect(acknowledged).toBe(false);
  resolve();
  expect(await pending).toEqual(close);
  const reopened = {...first,sequence:3};
  await authority.receive(reopened);
  expect(authority.admits(first,1)).toBe(false);
  expect(authority.paint(reopened,1)).toBe(true);
});

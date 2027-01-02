import { expect, test } from 'bun:test';
import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
import { MountIngress } from './bim-mount-ingress';

const vectors = JSON.parse(readFileSync(new URL('./bim-mount-ingress.vectors.json', import.meta.url), 'utf8')).cases;

test('committed transitions, refusal, same ID and independent windows match SQLite', async () => {
  const tokens = ['one', 'two', 'three'];
  const events: any[] = [];
  const ingress = new MountIngress('worker-session', () => tokens.shift()!, async event => { events.push(event); return { ...event }; });
  using db = new Database(':memory:');
  db.run('CREATE TABLE mounts (id TEXT PRIMARY KEY, sequence INTEGER NOT NULL, token TEXT)');
  for (const row of vectors) {
    if (row.type === 'mount') await ingress.mount(row.windowId, 'canvas');
    else expect(await ingress.close(row.windowId, async () => row.committed)).toBe(row.committed);
    if (row.committed) db.query('INSERT INTO mounts VALUES (?1, 1, ?2) ON CONFLICT(id) DO UPDATE SET sequence=sequence+1, token=excluded.token').run(row.windowId, row.type === 'mount' ? row.current : null);
    const oracle = db.query('SELECT sequence, token FROM mounts WHERE id=?1').get(row.windowId) as {sequence:number, token:string|null};
    expect(ingress.sequence(row.windowId)).toBe(row.sequence);
    expect(ingress.current(row.windowId)?.incarnation ?? null).toBe(row.current);
    expect(oracle).toEqual({sequence:row.sequence, token:row.current});
  }
  expect(events.map(e => e.sequence)).toEqual([1, 2, 3, 1]);
  expect(events[1].incarnation).toBe('one');
});

test('lost or mismatched acknowledgments retain exact retry and block that window only', async () => {
  const sent: any[] = [];
  let fail = true;
  const ingress = new MountIngress('worker-session', (() => { let n = 0; return () => 'token-' + ++n; })(), async event => {
    sent.push({ ...event });
    if (event.windowId === 'one' && fail) return { ...event, sequence: event.sequence + 1 };
    return { ...event };
  });
  await expect(ingress.mount('one', 'canvas')).rejects.toThrow();
  expect(ingress.current('one')).toBeNull();
  await expect(ingress.mount('one', 'canvas')).rejects.toThrow();
  await ingress.mount('two', 'canvas');
  fail = false;
  await ingress.retry('one');
  expect(sent[0]).toEqual(sent[2]);
  expect(ingress.current('one')?.incarnation).toBe('token-1');
  expect(ingress.current('two')?.incarnation).toBe('token-2');
});

test('committed close stays locally invalid while acknowledgment is lost', async () => {
  let fail = false;
  const events: any[] = [];
  const ingress = new MountIngress('session', () => 'unique', async event => { events.push({ ...event }); if (fail) throw new Error('lost'); return { ...event }; });
  await ingress.mount('one', 'canvas');
  fail = true;
  await expect(ingress.close('one', async () => true)).rejects.toThrow();
  expect(ingress.current('one')).toBeNull();
  await expect(ingress.mount('one', 'canvas')).rejects.toThrow();
  fail = false;
  await ingress.retry('one');
  expect(events[1]).toEqual(events[2]);
  await expect(ingress.mount('one', 'canvas')).rejects.toThrow();
});

test('close commit is serialized and a refusal keeps the mount', async () => {
  const ingress = new MountIngress('session', () => 'token', async event => structuredClone(event));
  const original = await ingress.mount('plan', 'canvas');
  let finish!: (value: boolean) => void;
  const close = ingress.close('plan', () => new Promise(resolve => { finish = resolve; }));
  await expect(ingress.close('plan', async () => true)).rejects.toThrow();
  expect(ingress.current('plan')).toEqual(original);
  finish(false);
  expect(await close).toBe(false);
  expect(ingress.current('plan')).toEqual(original);
});

test('unknown close outcome fails closed', async () => {
  const ingress = new MountIngress('session', () => 'token', async event => structuredClone(event));
  await ingress.mount('plan', 'canvas');
  await expect(ingress.close('plan', async () => { throw new Error('unknown outcome'); })).rejects.toThrow();
  expect(ingress.current('plan')).toBeNull();
  await expect(ingress.mount('plan', 'canvas')).rejects.toThrow();
  await expect(ingress.retry('plan')).rejects.toThrow();
});

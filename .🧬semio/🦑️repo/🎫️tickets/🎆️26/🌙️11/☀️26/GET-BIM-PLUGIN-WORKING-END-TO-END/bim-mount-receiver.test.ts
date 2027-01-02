import { expect, test } from 'bun:test';
import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
import { MountReceiver } from './bim-mount-receiver';
import type { MountTransition } from './bim-mount-ingress';

const rows = JSON.parse(readFileSync(new URL('./bim-mount-receiver.vectors.json', import.meta.url), 'utf8')).cases;

test('transition vectors agree with an independent SQLite state machine', async () => {
  const receiver = new MountReceiver('session', async () => {});
  using db = new Database(':memory:');
  db.run('CREATE TABLE state (id TEXT PRIMARY KEY, seq INTEGER, type TEXT, kind TEXT, token TEXT, current INTEGER)');
  for (const row of rows) {
    const event: MountTransition = { session: 'session', sequence: row.sequence, type: row.type, windowId: row.windowId, kind: row.kind, incarnation: row.incarnation };
    const prior = db.query('SELECT * FROM state WHERE id = ?').get(row.windowId) as any;
    const duplicate = prior && prior.seq === row.sequence && prior.type === row.type && prior.kind === row.kind && prior.token === row.incarnation;
    const next = row.sequence === (prior?.seq ?? 0) + 1;
    const legal = row.type === 'mount' ? !prior?.current : !!prior?.current && prior.kind === row.kind && prior.token === row.incarnation;
    const accepted = !!duplicate || (next && legal);
    if (accepted && !duplicate) db.query('INSERT OR REPLACE INTO state VALUES (?, ?, ?, ?, ?, ?)').run(row.windowId, row.sequence, row.type, row.kind, row.incarnation, row.type === 'mount' ? row.sequence : null);
    expect(accepted).toBe(row.accepted);
    if (accepted) expect(await receiver.receive(event)).toEqual(event);
    else await expect(receiver.receive(event)).rejects.toThrow();
    const state = db.query('SELECT current FROM state WHERE id = ?').get(row.windowId) as any;
    expect(receiver.current(row.windowId)?.sequence ?? null).toBe(state?.current ?? null);
    expect(state?.current ?? null).toBe(row.current);
  }
});

test('pending close immediately revokes paint and waits for prior publications independently', async () => {
  let finish!: () => void;
  let calls = 0;
  const receiver = new MountReceiver('session', async () => { calls++; await new Promise<void>(resolve => { finish = resolve; }); });
  const a: MountTransition = { session: 'session', sequence: 1, type: 'mount', windowId: 'a', kind: 'canvas', incarnation: 'token' };
  const b: MountTransition = { ...a, windowId: 'b' };
  await receiver.receive(a);
  await receiver.receive(b);
  expect(receiver.paint(a, 4)).toBe(true);
  expect(receiver.admits(a, 4)).toBe(true);
  const close: MountTransition = { ...a, type: 'close', sequence: 2 };
  const closing = receiver.receive(close);
  const retry = receiver.receive({ ...close });
  expect(receiver.current('a')).toBeNull();
  expect(receiver.admits(a, 4)).toBe(false);
  expect(receiver.paint(a, 5)).toBe(false);
  await expect(receiver.receive({ ...a, sequence: 3 })).rejects.toThrow();
  expect(receiver.paint(b, 7)).toBe(true);
  expect(receiver.admits(b, 7)).toBe(true);
  expect(calls).toBe(1);
  finish();
  expect(await closing).toEqual(close);
  expect(await retry).toEqual(close);
  const reopened = { ...a, sequence: 3 };
  await receiver.receive(reopened);
  expect(receiver.admits(a, 4)).toBe(false);
  expect(receiver.paint(reopened, 4)).toBe(true);
  expect(receiver.admits(reopened, 4)).toBe(true);
  expect(receiver.admits(a, 4)).toBe(false);
});

test('settle failure stays revoked and exact close retry can settle', async () => {
  let attempt = 0;
  const receiver = new MountReceiver('session', async () => { if (++attempt === 1) throw Error('failed'); });
  const mount: MountTransition = { session: 'session', sequence: 1, type: 'mount', windowId: 'a', kind: 'canvas', incarnation: 'x' };
  const close: MountTransition = { ...mount, sequence: 2, type: 'close' };
  await receiver.receive(mount);
  expect(receiver.paint(mount, 1)).toBe(true);
  await expect(receiver.receive(close)).rejects.toThrow();
  expect(receiver.admits(mount, 1)).toBe(false);
  await expect(receiver.receive({ ...close, incarnation: 'other' })).rejects.toThrow();
  expect(await receiver.receive(close)).toEqual(close);
  expect(attempt).toBe(2);
});

test('rejects invalid session, bounds, identities and revisions without revocation', async () => {
  const receiver = new MountReceiver('session', async () => {}, 1);
  const mount: MountTransition = { session: 'session', sequence: 1, type: 'mount', windowId: 'a', kind: 'canvas', incarnation: 'x' };
  await receiver.receive(mount);
  for (const bad of [{ ...mount, session: 'other' }, { ...mount, sequence: 0 }, { ...mount, sequence: Number.MAX_SAFE_INTEGER + 1 }, { ...mount, kind: '' }, { ...mount, windowId: 'b' }, { ...mount, incarnation: 'x'.repeat(129) }]) await expect(receiver.receive(bad)).rejects.toThrow();
  expect(receiver.current('a')).toEqual(mount);
  expect(receiver.paint(mount, 0)).toBe(false);
  expect(receiver.paint(mount, Number.MAX_SAFE_INTEGER + 1)).toBe(false);
  expect(receiver.admits(mount, 1)).toBe(false);
});

test('sender and receiver retain a refused mount and replay a lost close acknowledgment', async () => {
  const { MountIngress } = await import('./bim-mount-ingress');
  const receiver = new MountReceiver('session', async () => {});
  let loseClose = true;
  let next = 0;
  const sender = new MountIngress('session', () => String(++next), async event => {
    const ack = await receiver.receive(event);
    if (event.type === 'close' && loseClose) throw Error('lost acknowledgment');
    return ack;
  });
  const first = await sender.mount('plan', 'canvas');
  expect(receiver.paint(first, 1)).toBe(true);
  expect(await sender.close('plan', async () => false)).toBe(false);
  expect(receiver.admits(first, 1)).toBe(true);
  await expect(sender.close('plan', async () => true)).rejects.toThrow();
  expect(receiver.admits(first, 1)).toBe(false);
  loseClose = false;
  await sender.retry('plan');
  const second = await sender.mount('plan', 'canvas');
  expect(second.sequence).toBe(3);
  expect(receiver.admits(first, 1)).toBe(false);
  expect(receiver.paint(second, 2)).toBe(true);
  expect(receiver.admits(second, 2)).toBe(true);
});

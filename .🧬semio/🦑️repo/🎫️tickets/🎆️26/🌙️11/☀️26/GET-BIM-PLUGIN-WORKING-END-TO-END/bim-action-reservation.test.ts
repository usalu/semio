import { expect, test } from 'bun:test';
import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
import { ActionReservations } from './bim-action-reservation';
import type { MountTransition } from './bim-mount-ingress';

const mount: MountTransition = { session: 's', sequence: 1, type: 'mount', windowId: 'w', kind: 'canvas', incarnation: 'i' };
const close: MountTransition = { ...mount, sequence: 2, type: 'close' };
const tick = () => Promise.resolve();
const deferred = () => { let resolve!: () => void; const promise = new Promise<void>(r => { resolve = r; }); return { promise, resolve }; };

test('paint admission vectors agree with SQLite', async () => {
  const cases = JSON.parse(readFileSync(new URL('./bim-action-reservation.vectors.json', import.meta.url), 'utf8')).cases;
  using db = new Database(':memory:');
  db.run('CREATE TABLE paint (revision INTEGER)');
  for (const row of cases) {
    const owner = {}, boundary = new ActionReservations('s', owner, async () => {}, async () => {});
    await boundary.receiver.receive(mount);
    boundary.receiver.paint(mount, row.paint);
    db.run('DELETE FROM paint'); db.query('INSERT INTO paint VALUES (?)').run(row.paint);
    const expected = !!db.query('SELECT 1 FROM paint WHERE revision = ?').get(row.revision);
    expect(expected).toBe(row.accepted);
    const held = boundary.reserve(owner, owner, { mount, revision: row.revision });
    expect(!!held).toBe(expected);
    held?.noJob(owner);
  }
});

test('close revokes synchronously and drains queued reservations and typed custody independently', async () => {
  const owner = {}, custody = deferred(), terminal = deferred(), reply = deferred();
  const boundary = new ActionReservations('s', owner, async () => custody.promise, async (actualOwner, job) => { expect(actualOwner).toBe(owner); expect(job).toBe('job'); await terminal.promise; await reply.promise; });
  await boundary.receiver.receive(mount); boundary.receiver.paint(mount, 3);
  const a = boundary.reserve(owner, owner, { mount, revision: 3 })!;
  const b = boundary.reserve(owner, owner, { mount, revision: 3 })!;
  const other = { ...mount, windowId: 'other' };
  await boundary.receiver.receive(other); boundary.receiver.paint(other, 1);
  let done = false;
  const closing = boundary.receiver.receive(close).then(() => { done = true; });
  expect(boundary.reserve(owner, owner, { mount, revision: 3 })).toBeNull();
  expect(boundary.reserve(owner, owner, { mount: other, revision: 1 })).not.toBeNull();
  expect(() => a.noJob({})).toThrow();
  a.noJob(owner);
  b.started(owner, 'job');
  custody.resolve(); terminal.resolve(); await tick(); await tick(); expect(done).toBe(false);
  reply.resolve(); await closing; expect(done).toBe(true);
  const reopened = { ...mount, sequence: 3, incarnation: 'next' };
  await boundary.receiver.receive(reopened); boundary.receiver.paint(reopened, 3);
  expect(boundary.reserve(owner, owner, { mount, revision: 3 })).toBeNull();
  expect(boundary.reserve({}, owner, { mount: reopened, revision: 3 })).toBeNull();
});

test('failed settlement stays held until the exact operation settles on retry', async () => {
  let calls = 0;
  const wait = async () => { if (++calls === 1) throw Error('retired'); };
  const owner = {}, boundary = new ActionReservations('s', owner, async () => {}, wait);
  await boundary.receiver.receive(mount); boundary.receiver.paint(mount, 1);
  const held = boundary.reserve(owner, owner, { mount, revision: 1 })!;
  await expect(held.started(owner, 'job')).rejects.toThrow();
  expect(() => held.noJob(owner)).toThrow();
  let done = false; const closing = boundary.receiver.receive(close).then(() => { done = true; });
  await tick(); await tick(); expect(done).toBe(false);
  await expect(held.retry({})).rejects.toThrow();
  await held.retry(owner); await closing; expect(done).toBe(true);
});

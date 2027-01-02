import { expect, test } from 'bun:test';
import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
const stage = new URL('./🗑️generated/bim-mount-browser-stage/', import.meta.url);
const reviewBytes = readFileSync(new URL('review.json', stage));
expect(Bun.SHA256.hash(reviewBytes, 'hex')).toBe('7961302c816a1d200c334425a40ef327f1870ae1828b6e90b74f05b3162bad1e');
const rows = JSON.parse(reviewBytes.toString()).changes;
const row = rows.find((value: { path: string }) => value.path.endsWith('⌨️window-scope/mount.ts'));
const source = readFileSync(new URL(row.after, stage), 'utf8');
expect(Bun.SHA256.hash(source, 'hex')).toBe(row.after);
const path = resolve(row.path);
Bun.plugin({ name: 'staged mount source', setup(builder) { builder.onLoad({filter: /mount\.ts$/}, args => args.path === path ? { contents: source, loader: 'ts' } : undefined); } });
const { createWindowMountEventsV1, reconcileWindowMountsV1 } = await import(path);

test('actual mount module emits ordered serializable same-ID transitions', () => {
  const ledger = createWindowMountEventsV1('session');
  const events: any[] = [];
  const stop = ledger.subscribe((event: any) => { events.push(structuredClone(event)); expect(ledger.snapshot().some((value: any) => value.windowId === event.windowId)).toBe(event.type === 'mount'); });
  let mounts = reconcileWindowMountsV1(new Map(), new Set(['plan', 'section']));
  ledger.reconcile(mounts);
  ledger.reconcile(mounts);
  mounts = reconcileWindowMountsV1(mounts, new Set(['section']));
  ledger.reconcile(mounts);
  mounts = reconcileWindowMountsV1(mounts, new Set(['plan', 'section']));
  ledger.reconcile(mounts);
  expect(events.map(event => [event.windowId, event.type, event.sequence])).toEqual([['plan','mount',1],['section','mount',1],['plan','close',2],['plan','mount',3]]);
  expect(events[0].incarnation).toBe(events[2].incarnation);
  expect(events[3].incarnation).not.toBe(events[0].incarnation);
  using db = new Database(':memory:');
  const distinct = db.query('SELECT ?1 <> ?2 AS different').get(events[0].incarnation, events[3].incarnation);
  expect(distinct).toEqual({ different: 1 });
  expect(JSON.parse(JSON.stringify(events))).toEqual(events);
  stop();
  ledger.reconcile(new Map());
  expect(events).toHaveLength(4);
});

test('layout stage records both synchronous changes and committed layout effect', () => {
  const hook = rows.find((value: { path: string }) => value.path.includes('🟢️effective-mode-layout/🟦️.tsx'));
  const text = readFileSync(new URL(hook.after, stage), 'utf8');
  expect(Bun.SHA256.hash(text, 'hex')).toBe(hook.after);
  expect(text.match(/windowMountEvents\.reconcile\(mountedWindowOwnersRef\.current\)/g)).toHaveLength(2);
});

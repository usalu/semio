import { expect, mock, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { JSDOM } from 'jsdom';
import React, { act } from 'react';
import { createRoot } from 'react-dom/client';
const stage = new URL('./🗑️generated/bim-mount-browser-stage/', import.meta.url);
const rows = JSON.parse(readFileSync(new URL('review.json', stage), 'utf8')).changes;
const mount = rows.find((row: {path:string}) => row.path.endsWith('⌨️window-scope/mount.ts'));
const hook = rows.find((row: {path:string}) => row.path.includes('🟢️effective-mode-layout/🟦️.tsx'));
const hookPath = resolve(hook.path), mountPath = resolve(mount.path), hookDir = dirname(hookPath);
const stub = (path: string, value: any) => mock.module(resolve(hookDir, path), () => value);
mock.module('@semio-tech/framework', () => ({ windowLayoutWindowIdsV1: (layout: any) => new Set(layout.ids ?? []) }));
stub('../../../⚛️react-port/🟦️.ts', React);
stub('../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx', { LAYOUT_CHANGE_SETTLE_MS: 1, classifyWindowLayoutChange: () => null, resolveFrameworkLayoutSeed: () => ({ modeLayout: { ids: [] } }) });
stub('../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts', { shellLabelTextV1: () => '' });
stub('../../🪟️spawned-program/🟦️.ts', { spawnedShellLayoutToGuestV1: () => null, spawnedWindowKindOfInstanceV1: () => null });
stub('../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts', { partitionSessionWindows: () => ({fetched:[]}), sessionWindowInstances: () => [] });
stub('../../🧱️built-node-stores/🟦️.ts', { withLocalizedWindowKindLabels: () => [] });
Bun.plugin({ name: 'staged layout sources', setup(builder) { builder.onLoad({filter: /\.(ts|tsx)$/}, args => {
  const row = args.path === hookPath ? hook : args.path === mountPath ? mount : null;
  return row ? { contents: readFileSync(new URL(row.after, stage), 'utf8'), loader: args.path.endsWith('.tsx') ? 'tsx' : 'ts' } : undefined;
}); } });
const { useEffectiveModeLayoutState } = await import(hookPath);
test('mounted layout callback records both transitions even when React batches updates', async () => {
  const dom = new JSDOM('<div id="root"></div>');
  const globals = ['window','document','navigator','Node','Element','HTMLElement','IS_REACT_ACT_ENVIRONMENT'];
  const previous = new Map(globals.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
  for (const name of globals) Object.defineProperty(globalThis, name, { value: name === 'IS_REACT_ACT_ENVIRONMENT' ? true : Reflect.get(dom.window, name), configurable: true, writable: true });
  const ref = (current: any) => ({current});
  const args = {shellLayout:{ids:['plan']},session:null,extraWindowInstances:[],appLabelsOverlay:{},effectiveModeLayoutRef:ref(null),mountedWindowIdsRef:ref(new Set()),sessionRef:ref(null),unmountedSkippedWindowBodiesRef:ref(new Map()),mountedWindowOwnersRef:ref(new Map()),spawnedWorkspacesRef:ref(null),dispatch:()=>{},noteShellCommand:()=>{}};
  let value: any;
  const Probe = () => { value = useEffectiveModeLayoutState(args); return null; };
  const root = createRoot(document.getElementById('root')!);
  try {
    await act(async () => root.render(React.createElement(Probe)));
    const events: any[] = [];
    const stop = value.windowMountEvents.subscribe((event: any) => events.push(event));
    const original = value.windowMountEvents.snapshot()[0];
    await act(async () => { value.handleModeLayoutChange({ids:[]}); value.handleModeLayoutChange({ids:['plan']}); });
    expect(events.map(event => [event.type,event.sequence])).toEqual([['close',2],['mount',3]]);
    expect(events[0].incarnation).toBe(original.incarnation);
    expect(events[1].incarnation).not.toBe(original.incarnation);
    stop();
  } finally {
    await act(async () => root.unmount());
    for (const [name, descriptor] of previous) { if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name); }
    dom.window.close();
  }
});

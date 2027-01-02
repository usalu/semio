import { expect, mock, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { Database } from 'bun:sqlite';
import { JSDOM } from 'jsdom';
import React, { act } from 'react';
import { createRoot } from 'react-dom/client';
import pendingVectors from './bim-outline-pending-presentation.vectors.json';
import { prepareBimOutlinePresentationReleaseV1 } from './bim-outline-presentation-release-compose.ts';
const generated = join(import.meta.dirname, '🗑️generated');
const review = JSON.parse(readFileSync(join(generated, 'bim-outline-presentation-lifecycle-v2.json'), 'utf8'));
const row = review.changes.find((row: {path:string}) => row.path.includes('Canvas2dHost/🌳️outline/'));
const before = readFileSync(join(generated, 'sheet-objects', row.after), 'utf8');
const release = await prepareBimOutlinePresentationReleaseV1();
const source = release.outline;
const modulePath = resolve(row.path);
const { SharedBorderRow } = await import(resolve('🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx'));
mock.module('@semio-tech/ui-react', () => ({ SharedBorderRow, useTranslation: () => ({ i18n: { language: 'en' } }), windowChromeScrollClearanceVar: '--clearance' }));
mock.module('@semio-tech/framework', () => ({ canvas2dLayerRecords: () => [] }));
Bun.plugin({ name: 'outline presentation lifecycle', setup(builder) {
  builder.onLoad({ filter: /outline.*tsx/ }, args => args.path === modulePath ? { contents: source, loader: 'tsx' } : undefined);
} });
const { SelectionOutlineV1 } = await import(modulePath);
test('page presentation expires on A-B-A and same-ID remount, independently per window', async () => {
  expect(Bun.SHA256.hash(before, 'hex')).toBe('67008f80ae2f47c68befafc7b3514b12f6124792cc76ad7f61c80e690b282819');
  const dom = new JSDOM('<!doctype html><html><body><div id="one"></div><div id="two"></div></body></html>');
  const globals = ['window','document','navigator','Node','Element','HTMLElement','Event','KeyboardEvent','IS_REACT_ACT_ENVIRONMENT'];
  const previous = new Map(globals.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
  for (const name of globals) Object.defineProperty(globalThis, name, { value: name === 'IS_REACT_ACT_ENVIRONMENT' ? true : Reflect.get(dom.window, name), configurable: true, writable: true });
  using db = new Database(':memory:');
  const oracle = db.query('SELECT ?1 = ?2 AND ?3 = ?4 AS valid');
  const roots = [createRoot(document.getElementById('one')!), createRoot(document.getElementById('two')!)];
  const lifetimes: {isCurrent():boolean}[] = [];
  const page = { anchor:'A', action:'bimOutlinePage', step:2, earlier:'Previous', later:'Next' };
  const base = { mode:'mixed',label:'Elements',hint:'',domainId:'elements',total:4,offset:2,before:'b',after:null,summary:'',page,rows:['c','d'].map(id=>({id,label:id,selected:false,granularity:'wall'})) };
  const render = (value:unknown) => React.createElement(SelectionOutlineV1, { outline:value,onAction:(_a:unknown,_b:unknown,life:{isCurrent():boolean})=>{lifetimes.push(life);},onLeave(){} });
  try {
    await act(async()=>{roots[0]!.render(render(base));roots[1]!.render(render({...base}));});
    const lists = document.querySelectorAll<HTMLElement>('[role=listbox]');
    for (const list of lists) await act(async()=>list.dispatchEvent(new KeyboardEvent('keydown',{key:'PageUp',bubbles:true,cancelable:true})));
    expect(lifetimes).toHaveLength(2);
    expect(lifetimes.map(x=>x.isCurrent())).toEqual([true,true]);
    await act(async()=>roots[0]!.render(render({...base,page:{...page,anchor:'B'}})));
    await act(async()=>roots[0]!.render(render(base)));
    expect(lifetimes.map(x=>x.isCurrent())).toEqual([false,true]);
    expect(oracle.get('old','new','same','same')).toEqual({valid:0});
    await act(async()=>roots[1]!.unmount());
    expect(lifetimes[1]!.isCurrent()).toBe(false);
    const replacement=createRoot(document.getElementById('two')!);
    await act(async()=>replacement.render(render({...base})));
    expect(lifetimes[1]!.isCurrent()).toBe(false);
    await act(async()=>replacement.unmount());
  } finally {
    await act(async()=>roots[0]!.unmount());
    for (const [name, descriptor] of previous) { if (descriptor) Object.defineProperty(globalThis,name,descriptor); else Reflect.deleteProperty(globalThis,name); }
    dom.window.close();
  }
});

test('unsettled paging cannot lock or refocus a replacement presentation', async () => {
  const dom = new JSDOM('<!doctype html><main></main>');
  const globals = ['window','document','navigator','Node','Element','HTMLElement','Event','KeyboardEvent','IS_REACT_ACT_ENVIRONMENT'];
  const previous = new Map(globals.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
  for (const name of globals) Object.defineProperty(globalThis, name, { value: name === 'IS_REACT_ACT_ENVIRONMENT' ? true : Reflect.get(dom.window, name), configurable: true, writable: true });
  const root = createRoot(document.querySelector('main')!);
  const requests: { anchor: string; offset: number; settle(result: unknown): void }[] = [];
  const render = (anchor: string, offset: number) => React.createElement(SelectionOutlineV1, {
    outline: { mode:'mixed',label:'Elements',hint:'',domainId:'elements',total:8,offset,before:'prev',after:'next',summary:'',
      page:{anchor,action:'bimOutlinePage',step:2,earlier:'Previous',later:'Next'},
      rows:['c','d'].map(id=>({id,label:id,selected:false,granularity:'wall'})) },
    onAction: (_action: string, args: { anchor: string; offset: number }) => new Promise(resolve => requests.push({
      anchor: args.anchor, offset: args.offset, settle: resolve,
    })),
    onLeave() {},
  });
  const key = (name: string) => document.querySelector('[role=listbox]')!.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true }));
  try {
    for (const entry of pendingVectors) {
      await act(async () => {
        if ('anchor' in entry) root.render(render(entry.anchor, entry.offset));
        else if ('key' in entry) key(entry.key);
        else requests[entry.settle]!.settle({ kind: 'applied' });
      });
      expect(requests.map(({ anchor, offset }) => [anchor, offset]), JSON.stringify(entry)).toEqual(entry.requests);
    }
    using sql = new Database(':memory:');
    expect(sql.query('SELECT COUNT(DISTINCT value) AS count FROM json_each(?)').get(JSON.stringify(requests.slice(0, 3).map(x => [x.anchor, x.offset]))))
      .toEqual({ count: 3 });
  } finally {
    await act(async () => root.unmount());
    for (const [name, descriptor] of previous) { if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name); }
    dom.window.close();
  }
});

test("the combined review binds all seven browser lifecycle paths", async () => {
  const parent = JSON.parse(readFileSync(join(generated, "bim-ifc-model-views-6e4ff4711500a507e79f.json"), "utf8"));
  expect(release.review.changes.length).toBe(153);
  expect(release.review.changes.slice(0, 147).filter(entry => entry.path !== row.path)).toEqual(parent.changes.filter((entry: { path: string }) => entry.path !== row.path));
  expect(Bun.SHA256.hash(JSON.stringify(release.review) + "\n", "hex")).toBe("dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b");
  for (const change of review.changes) {
    const effective = release.review.changes.find(entry => entry.path === change.path)!;
    const contents = effective.path === row.path ? source : await Bun.file(join(generated, "sheet-objects", effective.after)).text();
    const parser = new Bun.Transpiler({ loader: effective.path.endsWith(".tsx") ? "tsx" : "ts" });
    expect(contents.length, effective.path).toBeGreaterThan(0);
    expect(() => parser.transformSync(contents), effective.path).not.toThrow();
  }
});

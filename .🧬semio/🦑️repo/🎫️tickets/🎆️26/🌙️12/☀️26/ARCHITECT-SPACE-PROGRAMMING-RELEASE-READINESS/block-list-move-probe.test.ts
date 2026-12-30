import { test, expect } from 'bun:test';
import { readFileSync } from 'node:fs';
import { Database } from 'bun:sqlite';
import { JSDOM } from 'jsdom';
import Ajv from 'ajv';
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import * as React from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts';
import { UiDriverProvider, DEFAULT_UI_DRIVER } from '@semio-tech/ui-react';
import { BlockListHost } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🟦️.tsx';
const fixture = JSON.parse(readFileSync(new URL('../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🧩️block-list/🔣️.json', import.meta.url), 'utf8'));
const schema = JSON.parse(readFileSync(new URL('../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧬️schema/🧩️block-list/🔣️.json', import.meta.url), 'utf8'));
const playbook = readFileSync(new URL('../../../../../../../✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🏗️builder/🪟️windows/🏗️builder/🦀️.rs', import.meta.url), 'utf8');
const playbookEditor = readFileSync(new URL('../../../../../../../✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs', import.meta.url), 'utf8');

test('schema and independent oracles admit the real capability only', () => {
 const validate = new Ajv({strict:false}).compile(schema); const db = new Database(':memory:');
 try { const query = db.query("SELECT EXISTS(SELECT 1 FROM json_each(?) WHERE value = 'moveStep') AS enabled");
  for(const row of fixture.movementCases){const value={steps:[],palette:[],...(row.commands===null?{}:{commands:row.commands})};expect(validate(value)).toBe(true);expect(Boolean((query.get(JSON.stringify(row.commands ?? [])) as any).enabled)).toBe(row.step);}
  expect(validate({steps:[],palette:[],commands:['moveSteep']})).toBe(false);
  expect(playbook).toContain('scene.commands = Some(vec!["moveStep".into()])');
  expect(playbookEditor).toContain('"moveStep" => Ok(PlaybookCommand::MoveStep');
 } finally { db.close(); }
});

test('real BlockList host gates step menu, keys and handle while preserving block handle', async () => {
 const dom = new JSDOM('<div id=app></div>', {url:'https://example.test/', pretendToBeVisual:true}); const w = dom.window;
 const previous = {window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,Node:globalThis.Node,MutationObserver:globalThis.MutationObserver,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};
 Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,Node:w.Node,MutationObserver:w.MutationObserver,IS_REACT_ACT_ENVIRONMENT:true});
 const root=createRoot(w.document.getElementById('app')!); const actions:any[]=[];
 const steps=[{id:'one',title:'One',blocks:[{id:'a',label:'A',kind:'text'}]},{id:'two',title:'Two',blocks:[]}];
 try {
  for(const row of fixture.movementCases){
   const node={surfaceId:'builder',controllerId:'playbook',blockList:{steps,palette:[],...(row.commands===null?{}:{commands:row.commands})}};
   await act(async()=>root.render(React.createElement(UiDriverProvider,{driver:DEFAULT_UI_DRIVER},React.createElement(BlockListHost,{node:node as any,onAction:(action:any)=>actions.push(action)}))));
   const title=w.document.querySelector<HTMLElement>('[data-bl-focus="step:one"]')!; expect(title).toBeTruthy();
   const header=title.closest('[data-bl-row="step"]')!; expect(Boolean(header.querySelector('[data-slot="drag-handle"]'))).toBe(row.step);
   expect(w.document.querySelector('[data-block-id="a"] [data-slot="drag-handle"]')).toBeTruthy();
   actions.length=0; const key=new w.KeyboardEvent('keydown',{key:'ArrowDown',altKey:true,bubbles:true,cancelable:true});
   await act(async()=>title.dispatchEvent(key)); expect(key.defaultPrevented).toBe(row.step);
   expect(actions.map(value=>[value.action,value.args])).toEqual(row.step?[["moveStep",{stepId:'one',index:1}]]:[]);
   await act(async()=>title.dispatchEvent(new w.MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:20,clientY:20})));
   const move = w.document.getElementById('block-list.move-down');
   expect(Boolean(move)).toBe(row.step);
   if (move) { actions.length=0; await act(async()=>move.dispatchEvent(new w.MouseEvent('click',{bubbles:true}))); expect(actions.map(value=>[value.action,value.args])).toEqual([["moveStep",{stepId:'one',index:1}]]); }
   await act(async()=>root.render(null));
  }
 } finally { await act(async()=>root.unmount());Object.assign(globalThis,previous);w.close(); }
});

test('surface drag and revocation follow the current step capability', async () => {
 const dom = new JSDOM('<div id=app></div>', {url:'https://example.test/', pretendToBeVisual:true}); const w = dom.window;
 const previous = {window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,Node:globalThis.Node,MutationObserver:globalThis.MutationObserver,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};
 Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,Node:w.Node,MutationObserver:w.MutationObserver,IS_REACT_ACT_ENVIRONMENT:true});
 const root=createRoot(w.document.getElementById('app')!);const actions:any[]=[];
 const steps=[{id:'one',title:'One',blocks:[{id:'a',label:'A',kind:'text'}]},{id:'two',title:'Two',blocks:[]}];
 const render = async (commands:string[], drag:'handle'|'surface') => { const node={surfaceId:'builder',controllerId:'playbook',blockList:{steps,palette:[],commands}};await act(async()=>root.render(React.createElement(UiDriverProvider,{driver:{...DEFAULT_UI_DRIVER,drag}},React.createElement(BlockListHost,{node:node as any,onAction:(action:any)=>actions.push(action)}))));for(const [i,el] of [...w.document.querySelectorAll<HTMLElement>('[data-bl-step]')].entries()) el.getBoundingClientRect=()=>({top:i*100,bottom:(i+1)*100,left:0,right:200,width:200,height:100,x:0,y:i*100,toJSON(){return {}}}) as DOMRect;};
 const pointer = (kind:string, y:number) => {const e=new w.MouseEvent(kind,{bubbles:true,cancelable:true,button:0,clientX:10,clientY:y});Object.defineProperties(e,{pointerId:{value:7},pointerType:{value:'mouse'}});return e;};
 try {
  for(const enabled of [false,true]){
   actions.length=0;await render(enabled?['moveStep']:[],'surface');const title=w.document.querySelector<HTMLElement>('[data-bl-focus="step:one"]')!;
   await act(async()=>{title.dispatchEvent(pointer('pointerdown',20));w.dispatchEvent(pointer('pointermove',190));w.dispatchEvent(pointer('pointerup',190));});
   expect(actions.map(value=>[value.action,value.args])).toEqual(enabled?[["moveStep",{stepId:'one',index:1}]]:[]);
  }
  actions.length=0;await render(['moveStep'],'handle');const grip=w.document.querySelector<HTMLElement>('[data-bl-row="step"][data-bl-step-id="one"] [data-slot="drag-handle"]')!;
  await act(async()=>{grip.dispatchEvent(pointer('pointerdown',20));w.dispatchEvent(pointer('pointermove',190));});
  await render([],'handle');await act(async()=>w.dispatchEvent(pointer('pointerup',190)));expect(actions).toEqual([]);
 } finally {await act(async()=>root.unmount());Object.assign(globalThis,previous);w.close();}
});

import {expect,test} from "bun:test";
import fixture from "./draft-readiness.json" with {type:"json"};
import {fillNormDraft} from "../🏃️driver/🟦️.ts";
import type {Locator} from "playwright";

function draftFor(editable: object): Locator {
 const eligible = Symbol();
 return {
  page: () => ({locator: (selector: string) => {
   expect(selector).toContain('textarea:not(:disabled):not([readonly])');
   expect(selector).toContain('[data-text-editor-ready="true"]');
   return eligible;
  }}),
  and: (locator: symbol) => {
   expect(locator).toBe(eligible);
   return editable;
  },
 } as unknown as Locator;
}


test("draft helper waits for the real WASM readiness before paste and preserves lazy fallback blur",async()=>{
 const events:string[]=[],gate=Promise.withResolvers<void>();
 const wasm={getAttribute:async()=>"surface.textbox",waitFor:async()=>{await gate.promise;events.push("ready");},focus:async()=>{events.push("focus");},press:async(key:string)=>{events.push(key);},evaluate:async()=>{events.push("paste");}};
 const running=fillNormDraft(draftFor(wasm),"value");
 await Promise.resolve();await Promise.resolve();expect(events).toEqual([]);gate.resolve();await running;expect(events).toEqual(fixture.wasm);
 events.length=0;
 const fallback={getAttribute:async()=>"surface.editor",waitFor:async()=>{},fill:async()=>{events.push("fill");},press:async(key:string)=>{events.push(key);}};
 await fillNormDraft(draftFor(fallback),"value");expect(events).toEqual(fixture.fallback);
});

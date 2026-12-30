// @vitest-environment jsdom
/** 🎯️ The Move pick and the resulting edit share the confirmed layer owner. */
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { mat2d } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay } from "../../🟦️.tsx";
import fixture from "./🔣️.json";
vi.mock("@semio-tech/ui-react",async original=>({...await original<typeof import("@semio-tech/ui-react")>(),useTranslation:()=>({i18n:{resolvedLanguage:"en"}})}));
afterEach(()=>{cleanup();vi.restoreAllMocks();vi.unstubAllGlobals();});
function mounted(){
 vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
 const container=createRef<HTMLDivElement>(),camera={current:{x:0,y:0,zoom:1},subscribe:()=>()=>{}};
 const ids=[fixture.initial,fixture.picked,fixture.newer],layers=ids.map(id=>({kind:"pixel",id,imageKey:"k",width:8,height:4}));
 let selected=fixture.initial,hit=fixture.picked;const receipts:Array<(value:unknown)=>void>=[],moved:Array<{id:string;dx:number;dy:number}>=[];
 const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{if(action==="interactionSelect")return new Promise(resolve=>receipts.push(resolve));if(action==="nudgeLayer"){if(args!.layerId!==selected)return Promise.resolve({kind:"refused"});moved.push({id:selected,dx:args!.dx as number,dy:args!.dy as number});}return Promise.resolve({kind:"applied"});});
 const props={tool:"transformMove" as const,documentJson:JSON.stringify({canvas:{x:-50,y:-50,width:100,height:100},layers}),assetsJson:"{}",assetExtentsJson:JSON.stringify({k:{width:8,height:4}}),paintTarget:"pixels" as const,camera,container,dispatch,onWheel:()=>{},onPreview:()=>{},autoSelect:true,pick:()=>({id:hit,groups:[]})};
 const view=render(<div ref={container}><TransformOverlay {...props} selectionJson={JSON.stringify([selected])}/></div>);container.current!.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
 const surface=view.getByRole("application",{name:"Move"});surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
 return {surface,dispatch,receipts,moved,view,setHit:(id:string)=>{hit=id},setAuthoritative:(id:string)=>{selected=id},publish:(id:string)=>{selected=id;view.rerender(<div ref={container}><TransformOverlay {...props} selectionJson={JSON.stringify([id])}/></div>);}};
}
for(const route of ["keyboard","pointer"] as const)for(const outcome of ["refused","applied"] as const)it(`${route} pick ${outcome} retains exact target`,async()=>{
 const m=mounted();
 if(route==="keyboard"){fireEvent.keyDown(m.surface,{key:"Enter"});fireEvent.keyDown(m.surface,{key:"ArrowRight"});}
 else {fireEvent.pointerDown(m.surface,{pointerId:1,button:0,clientX:fixture.dragFrom[0],clientY:fixture.dragFrom[1]});fireEvent.pointerMove(m.surface,{pointerId:1,clientX:fixture.dragTo[0],clientY:fixture.dragTo[1]});fireEvent.pointerUp(m.surface,{pointerId:1,clientX:fixture.dragTo[0],clientY:fixture.dragTo[1]});}
 expect(m.receipts).toHaveLength(1);expect(m.moved).toEqual([]);
 if(outcome==="applied")m.setAuthoritative(fixture.picked);await act(async()=>{m.receipts[0]!({kind:outcome});});
 if(outcome==="refused"){expect(m.moved).toEqual([]);await waitFor(()=>expect(m.view.container.textContent).toContain("The change could not be applied"));fireEvent.keyDown(m.surface,{key:"ArrowRight"});await waitFor(()=>expect(m.moved).toEqual([{id:fixture.initial,dx:1,dy:0}]));}
 else {m.publish(fixture.picked);const delta=route==="keyboard"?fixture.keyboardDelta:fixture.delta;const matrix=mat2d.translate(mat2d.create(),mat2d.create(),delta as [number,number]);await waitFor(()=>expect(m.moved).toEqual([{id:fixture.picked,dx:matrix[4],dy:matrix[5]}]));}
});
it("an older refusal cannot retire a newer pick",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});m.setHit(fixture.newer);fireEvent.keyDown(m.surface,{key:"Enter"});expect(m.receipts).toHaveLength(1);
 await act(async()=>{m.receipts[0]!({kind:"refused"});});expect(m.receipts).toHaveLength(2);fireEvent.keyDown(m.surface,{key:"ArrowRight"});expect(m.moved).toEqual([]);
 m.setAuthoritative(fixture.newer);await act(async()=>{m.receipts[1]!({kind:"applied"});});m.publish(fixture.newer);await waitFor(()=>expect(m.moved).toEqual([{id:fixture.newer,dx:1,dy:0}]));
});

it("an older selection publication does not cancel the latest pick",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});m.setHit(fixture.newer);fireEvent.keyDown(m.surface,{key:"Enter"});fireEvent.keyDown(m.surface,{key:"ArrowRight"});
 m.setAuthoritative(fixture.picked);await act(async()=>{m.receipts[0]!({kind:"applied"});});m.publish(fixture.picked);expect(m.moved).toEqual([]);
 m.setAuthoritative(fixture.newer);await act(async()=>{m.receipts[1]!({kind:"applied"});});m.publish(fixture.newer);await waitFor(()=>expect(m.moved).toEqual([{id:fixture.newer,dx:1,dy:0}]));
});

it("a successful receipt with a different actor selection refuses rather than moving it",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});fireEvent.keyDown(m.surface,{key:"ArrowRight"});
 await act(async()=>{m.receipts[0]!({kind:"applied"});});
 expect(m.moved).toEqual([]);await waitFor(()=>expect(m.view.container.textContent).toContain("The change could not be applied"));
});
it("A to B to C to B keeps the newest target when older receipts arrive",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});m.setHit(fixture.newer);fireEvent.keyDown(m.surface,{key:"Enter"});m.setHit(fixture.picked);fireEvent.keyDown(m.surface,{key:"Enter"});fireEvent.keyDown(m.surface,{key:"ArrowRight"});
 expect(m.receipts).toHaveLength(1);m.setAuthoritative(fixture.picked);await act(async()=>{m.receipts[0]!({kind:"applied"});});expect(m.moved).toEqual([]);expect(m.receipts).toHaveLength(2);
 m.setAuthoritative(fixture.picked);await act(async()=>{m.receipts[1]!({kind:"applied"});});expect(m.moved).toEqual([{id:fixture.picked,dx:1,dy:0}]);
});

it("an applied unchanged selection does not retain an optimistic target",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});await act(async()=>{m.receipts[0]!({kind:"applied"});});
 fireEvent.keyDown(m.surface,{key:"ArrowRight"});expect(m.moved).toEqual([{id:fixture.initial,dx:1,dy:0}]);
});

it("Escape cancels a move waiting for its pick",async()=>{
 const m=mounted();fireEvent.keyDown(m.surface,{key:"Enter"});fireEvent.keyDown(m.surface,{key:"ArrowRight"});fireEvent.keyDown(m.surface,{key:"Escape"});
 m.setAuthoritative(fixture.picked);await act(async()=>{m.receipts[0]!({kind:"applied"});});expect(m.moved).toEqual([]);
});

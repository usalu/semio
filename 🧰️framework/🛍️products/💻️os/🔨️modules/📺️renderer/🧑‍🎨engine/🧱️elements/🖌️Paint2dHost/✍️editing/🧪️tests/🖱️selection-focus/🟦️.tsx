import pressContract from "../../../../⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🪣️host-retirement-fill-and-stroke-laws/press.json";
import Ajv from "ajv";
import {mat2d,vec2} from "gl-matrix";
import sceneEditingSchema from "../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🎚️editing/🧬️schema/🔣️.json";
import sceneEditingFixture from "../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎚️paint2d-editing/🔣️.json";
import { DEFAULT_PAINT_TOOLS } from "../../🖌️tools/🟦️.ts";
import fillRetrySchema from "./fill-retry.schema.json";
import fillRetry from "./fill-retry.json";
import {createShellScope,ShellScopeProvider} from "@semio-tech/ui-react";
import {createMemoryStoragePort} from "@semio-tech/framework";
import {runAfterReleaseV1} from "../../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import {RasterStackJob} from "../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import Ajv2020 from "ajv/dist/2020.js";
import selectionSchema from "../../../../../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels/🧬️schema/🔣️.json";
import selectionExtents from "../../../../../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels/🧪️tests/extents.json";
import {Base64DecodeCursor} from "@semio-tech/framework/io/base64";
import sourceFixture from "../../📥️source/🧪️tests/🔣️.json";
/** 🧪️ Moving focus to the tools must preserve an asynchronously computed pixel selection. */
import {act,cleanup,fireEvent,render,waitFor as waitForWithin} from "@semio-tech/ui-react/test";
import {afterEach,expect,test,TestRunner,vi} from "vitest";
import sharp from "sharp";
import {PixelEditingOverlay as ControlledPixelEditingOverlay} from "../../🟦️.tsx";
import {useState,type ComponentProps} from "react";

/** ⏳ Waits for an asynchronous editing job under the test's own budget: a loaded machine delays the job, it never races a 1 s default. */
const waitFor:typeof waitForWithin=(check,timeoutMs)=>waitForWithin(check,Math.max(timeoutMs??0,TestRunner.getCurrentTest()!.timeout));

/** 🧊️ Holds the job's next zero-delay turn yield from `hold` until `release`, so the test observes the UI at an exact job step instead of racing the timer queue: the job asks for its yield right after the step that called `hold`, and nothing else schedules a zero-delay timer in between. */
function jobStepGate(){
  const real=globalThis.setTimeout;let armed=false,held:(()=>void)|null=null;
  vi.spyOn(globalThis,"setTimeout").mockImplementation(((handler:TimerHandler,delay?:number,...args:unknown[])=>{
    if(armed&&!delay){armed=false;held=()=>{real(handler as never,0,...args);};return 0 as unknown as ReturnType<typeof setTimeout>;}
    return real(handler as never,delay,...args);
  }) as unknown as typeof setTimeout);
  return {hold:()=>{armed=true;},release:()=>{const resume=held;held=null;resume?.();}};
}

/** 🎛️ Applies semantic config commands as the editor does before republishing its scene. */
function PixelEditingOverlay(props:Omit<ComponentProps<typeof ControlledPixelEditingOverlay>,"paintTarget"|"maskValue"> & {paintTarget?:"pixels"|"mask";maskValue?:number}){
  const [pixelSelectionJson,setSelection]=useState(props.pixelSelectionJson);
  return <ControlledPixelEditingOverlay {...props} pixelSelectionJson={pixelSelectionJson} paintTarget={props.paintTarget??"pixels"} maskValue={props.maskValue??255} dispatch={(action,args,lifecycle)=>{
    const result=lifecycle===undefined?props.dispatch(action,args):props.dispatch(action,args,lifecycle);
    const apply=async(outcome:unknown)=>{
      if(action!=="selectPixels"||(outcome&&typeof outcome==="object"&&"kind" in outcome&&["refused","superseded"].includes(String(outcome.kind))))return outcome;
      if(args!.method==="none"){setSelection(undefined);return outcome;}
      const width=args!.width as number,height=args!.height as number,method=args!.method;
      let spans:{start:number;length:number;coverage:number}[]=[];
      if(method==="all"||method==="invert")spans=[{start:0,length:width*height,coverage:255}];
      else if(method==="rectangle"){
        const [[x1,y1],[x2,y2]]=JSON.parse(args!.path as string) as [[number,number],[number,number]];
        const x=Math.min(x1,x2),y=Math.min(y1,y2),w=Math.abs(x2-x1),h=Math.abs(y2-y1);
        const {data}=await sharp(Buffer.from(`<svg width="${width}" height="${height}"><rect x="${x}" y="${y}" width="${w}" height="${h}" fill="white"/></svg>`)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
        for(let i=0;i<width*height;i++)if(data[i*4+3])spans.push({start:i,length:1,coverage:data[i*4+3]!});
      }
      setSelection(JSON.stringify({layerId:args!.layerId,target:args!.target,width,height,spans}));return outcome;
    };
    if(result instanceof Promise)return result.then(apply);
    return apply(result);
  }}/>;
}
const editCalls=(dispatch:{mock:{calls:any[][]}})=>dispatch.mock.calls.filter(call=>["transformImage","fillSelection","maskFromSelection","paintStroke","applyFilter"].includes(call[0]));
import fixture from "../🧫️fixtures/🖱️selection-focus/🔣️.json";
import spaceTools from "../🧫️fixtures/⌨️space-tools/🔣️.json";
const editTask=expect.objectContaining({taskTitle:fixture.editTaskTitle});
/** 🪪️ A paint edit without the press id the guest's ledger names. */
const unpressed=({press,...payload}:Record<string,unknown>)=>payload;

vi.mock("@semio-tech/ui-react",async original=>({...await original<typeof import("@semio-tech/ui-react")>(),useTranslation:()=>({i18n:{resolvedLanguage:"en"}})}));
vi.mock("../../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts",()=>({canvasPinchCamera:()=>({x:0,y:0,zoom:1})}));
afterEach(()=>{cleanup();vi.restoreAllMocks();vi.unstubAllGlobals();});

for(const tool of ["Color picker","Magic wand"])test(tool+(tool==="Color picker"?" prepares actual image bytes":" submits its seed without browser source preparation"),async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const row=sourceFixture.browser,data=Uint8ClampedArray.from(row.pixels),close=vi.fn();
  const png=await sharp(Buffer.from(row.pixels),{raw:{width:row.width,height:row.height,channels:4}}).png().toBuffer();
  const bitmap=vi.fn(async(blob:Blob)=>{
    const bytes=await new Promise<ArrayBuffer>((resolve,reject)=>{const reader=new FileReader();reader.onload=()=>resolve(reader.result as ArrayBuffer);reader.onerror=()=>reject(reader.error);reader.readAsArrayBuffer(blob);});
    const decoded=await sharp(Buffer.from(bytes)).raw().toBuffer();
    expect([...decoded]).toEqual(row.pixels);return {width:row.width,height:row.height,close};
  });
  vi.stubGlobal("createImageBitmap",bitmap);
  let cropped=0;
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockImplementation(function(this:HTMLCanvasElement){
    return this.width===1&&this.height===1?{drawImage:(_:unknown,x:number,y:number)=>{cropped=(y*row.width+x)*4;},getImageData:()=>({data:data.slice(cropped,cropped+4)})} as unknown as CanvasRenderingContext2D:null;
  } as unknown as HTMLCanvasElement["getContext"]);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:row.width,height:row.height,imageKey:"source"}]})} assetsJson={JSON.stringify({source:{mime:"image/png",data:png.toString("base64")}})} assetExtentsJson={JSON.stringify({source:{width:row.width,height:row.height}})} selectionJson='["p"]' activeUtility={tool==="Color picker"?"sampleColor":"selectWand"} brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  const command=tool==="Color picker"?"setBrushColor":"selectPixels";
  await waitFor(()=>expect(dispatch.mock.calls.some(call=>call[0]===command)).toBe(true));
  expect(bitmap).toHaveBeenCalledTimes(tool==="Color picker"?1:0);expect(close).toHaveBeenCalledTimes(tool==="Color picker"?1:0);
  if(tool==="Color picker")expect(dispatch).toHaveBeenCalledWith(command,{value:row.foreground});
  else expect(dispatch).toHaveBeenCalledWith(command,{layerId:"p",target:"pixels",width:row.width,height:row.height,method:"wand",mode:"replace",path:JSON.stringify([[row.width/2,row.height/2]]),expectedImageKey:"source"},editTask);
});

for(const tool of ["Color picker"])test(tool+" cancels encoded source preparation before browser decode",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const bitmap=vi.fn();vi.stubGlobal("createImageBitmap",bitmap);
  const step=Base64DecodeCursor.prototype.step,gate=jobStepGate();
  vi.spyOn(Base64DecodeCursor.prototype,"step").mockImplementation(function(this:Base64DecodeCursor,...args:Parameters<typeof step>){const outcome=step.apply(this,args);if(outcome!=="complete")gate.hold();return outcome;});
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const encoded=sourceFixture.large.pattern.repeat(sourceFixture.large.repeat);
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":2,"height":1,"imageKey":"source"}]}' assetsJson={JSON.stringify({source:{mime:"image/png",data:encoded}})} assetExtentsJson='{"source":{"width":2,"height":1}}' selectionJson='["p"]' activeUtility="sampleColor" brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  await waitFor(()=>expect(view.container.querySelector("progress")!.value).toBeGreaterThan(0));
  fireEvent.keyDown(canvas,{key:"Escape"});gate.release();
  await waitFor(()=>expect(view.container.querySelector("progress")).toBeNull());
  expect(bitmap).not.toHaveBeenCalled();expect(dispatch).not.toHaveBeenCalled();
});


test("editor reports readiness for the current published pixel selection",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const {width,height,spans,cases}=fixture.publishedSelection;
  const {data}=await sharp(Buffer.from('<svg width="2" height="1"><rect width="1" height="1" fill="white"/></svg>')).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect(spans).toEqual([{start:0,length:1,coverage:data[3]}]);
  expect(data[7]).toBe(0);
  const host=document.createElement("div"),dispatch=vi.fn();
  const props={documentJson:JSON.stringify({layers:[{kind:"pixel",id:"p",width,height}]}),assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility:"selectMarquee",brushSize:1,brushOpacity:1,brushColor:"#000000",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},paintTarget:"pixels" as const,maskValue:255,dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const stringify=vi.spyOn(JSON,"stringify");
  const view=render(<ControlledPixelEditingOverlay {...props}/>);
  const editor=view.getByRole("application",{name:"Image editor"});
  expect(editor.getAttribute("data-pixel-selection")).toBeNull();
  for(const row of cases){
    const pixelSelectionJson=JSON.stringify({layerId:row.layerId,target:row.target,width:row.width,height,spans:row.empty?[]:spans});
    await act(async()=>{view.rerender(<ControlledPixelEditingOverlay {...props} pixelSelectionJson={pixelSelectionJson}/>);});
    if(row.ready){
      await waitFor(()=>expect(editor.getAttribute("data-pixel-selection")).toBe("ready"));
      stringify.mockClear();
      await act(async()=>{view.rerender(<ControlledPixelEditingOverlay {...props} brushSize={2} pixelSelectionJson={pixelSelectionJson}/>);});
      expect(editor.getAttribute("data-pixel-selection")).toBe("ready");
      expect(stringify.mock.calls.filter(([value])=>Array.isArray(value)&&value.includes(pixelSelectionJson))).toHaveLength(0);
    }else expect(editor.getAttribute("data-pixel-selection")).toBeNull();
  }
});

test("selection survives focus moving away from the canvas",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div");
  host.getBoundingClientRect=()=>({left:0,top:0,width:fixture.viewportWidth,height:fixture.viewportHeight} as DOMRect);
  const dispatch=vi.fn();
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:fixture.width,height:fixture.height,transform:{x:0,y:0,a:1,b:0,c:0,d:1}}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="selectMarquee" brushSize={24} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  await act(async()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]}));
    canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:fixture.end[0],clientY:fixture.end[1]}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:fixture.end[0],clientY:fixture.end[1]}));
    fireEvent.blur(canvas);
  });
  await waitFor(()=>expect(view.getByText("Edit submitted")).toBeTruthy());
  await waitFor(()=>expect(view.container.querySelector("progress")).toBeNull());
  const published=dispatch.mock.calls.filter(call=>call[0]==="selectPixels").at(-1)!;
  const validate=new Ajv2020().compile(selectionSchema);
  expect(validate(published[1]),JSON.stringify(validate.errors)).toBe(true);
  for(const width of selectionExtents.accepted)expect(validate({...published[1],width})).toBe(true);
  for(const width of selectionExtents.rejected)expect(validate({...published[1],width})).toBe(false);
  expect(published[1]).toEqual({layerId:"p",target:"pixels",width:fixture.width,height:fixture.height,expectedImageKey:null,method:"rectangle",mode:"replace",path:JSON.stringify([[fixture.pixelBounds.x,fixture.pixelBounds.y],[fixture.pixelBounds.x+fixture.pixelBounds.width,fixture.pixelBounds.y+fixture.pixelBounds.height]])});
  const b=fixture.pixelBounds;
  const {data}=await sharp(Buffer.from(`<svg width="${fixture.width}" height="${fixture.height}"><rect x="${b.x}" y="${b.y}" width="${b.width}" height="${b.height}" fill="white"/></svg>`)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect(Array.from({length:fixture.width*fixture.height},(_,i)=>data[i*4+3]).filter(Boolean)).toHaveLength(b.width*b.height);
  await act(async()=>{fireEvent.keyDown(canvas,{key:"d",ctrlKey:true});});
  await waitFor(()=>expect(dispatch.mock.calls.at(-1)?.[1]).toMatchObject({method:"none"}));
});

for(const kind of ["pixel","group"]) test(kind+" mask target dispatches coverage strokes and selection",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind,id:"p",...(kind==="pixel"?{width:3,height:1,imageKey:"source"}:{children:[]}),mask:{enabled:true,linked:true,invert:false,width:3,height:1,imageKey:"mask",transform:{x:0,y:0,a:1,b:0,c:0,d:1}}}]})} assetsJson="{}" assetExtentsJson='{"source":{"width":3,"height":1},"mask":{"width":3,"height":1}}' selectionJson='["p"]' activeUtility="paintEraser" paintTarget="mask" maskValue={64} brushSize={1} brushOpacity={0.5} brushColor="#ff0000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));
  });
  await waitFor(()=>expect(dispatch.mock.calls.some(call=>call[0]==="paintStroke")).toBe(true),10_000);
  const payload=dispatch.mock.calls.find(call=>call[0]==="paintStroke")![1];
  expect(unpressed(payload)).toEqual({layerId:"p",tool:"eraser",xs:[1.5,1.5],ys:[0.5,0.5]});
  expect(dispatch.mock.calls.some(call=>call[0]==="fillSelection")).toBe(false);
  await waitFor(()=>expect(view.getByText("Edit submitted")).toBeTruthy());
  fireEvent.keyDown(canvas,{key:"a",ctrlKey:true});
  await waitFor(()=>expect(dispatch).toHaveBeenLastCalledWith("selectPixels",{layerId:"p",target:"mask",width:3,height:1,expectedImageKey:"mask",method:"all",mode:"replace",path:"[]"},editTask));
});

for(const modifier of fixture.selectionControls.keyboardModifiers)test(modifier+" selection shortcuts wait for authoritative receipt",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const {width,height}=fixture.selectionControls;
  let settle!:(value:unknown)=>void;const receipt=new Promise(resolve=>{settle=resolve;}),dispatch=vi.fn((_action:string,_args?:Record<string,unknown>)=>receipt);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width,height}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" brushSize={24} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:document.createElement("div")}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  fireEvent.keyDown(canvas,{key:"a",code:"KeyA",[modifier]:true});fireEvent.keyDown(canvas,{key:"d",code:"KeyD",[modifier]:true});
  expect(dispatch).toHaveBeenCalledTimes(1);expect(dispatch.mock.calls[0]![0]).toBe("selectPixels");
  await act(async()=>{settle({kind:"applied"});await receipt;});
  await waitFor(()=>expect(view.container.querySelector("progress")).toBeNull());
  fireEvent.keyDown(canvas,{key:"d",code:"KeyD",[modifier]:true});
  await waitFor(()=>expect(dispatch).toHaveBeenLastCalledWith("selectPixels",{layerId:"p",target:"pixels",width,height,expectedImageKey:null,method:"none",mode:"replace",path:"[]"},editTask));
});

for(const row of fixture.selectionIntents)for(const cancellation of [null,...fixture.selectionCancellation])test(row.method+" "+row.mode+" "+(cancellation??"submits intrinsic intent"),async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const props={documentJson:'{"layers":[{"kind":"pixel","id":"p","width":64,"height":64}]}',assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility:({rectangle:"selectMarquee",ellipse:"selectEllipse",lasso:"selectLasso"} as const)[row.method as "rectangle"|"ellipse"|"lasso"],brushSize:1,brushOpacity:1,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const view=render(<PixelEditingOverlay {...props} selectionMerge={row.mode as "replace"|"add"|"subtract"|"intersect"}/>),canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:row.start[0],clientY:row.start[1]});
  if("middle" in row&&row.middle)fireEvent.pointerMove(canvas,{pointerId:1,button:0,clientX:row.middle[0],clientY:row.middle[1]});
  if(cancellation==="pointercancel")fireEvent.pointerCancel(canvas,{pointerId:1});
  else if(cancellation==="Escape")fireEvent.keyDown(canvas,{key:"Escape"});
  else if(cancellation==="Pan canvas")view.rerender(<PixelEditingOverlay {...props} activeUtility="panCanvas"/>);
  else if(cancellation==="Switch utility")view.rerender(<PixelEditingOverlay {...props} activeUtility="paintBrush"/>);
  fireEvent.pointerUp(canvas,{pointerId:1,button:0,clientX:row.end[0],clientY:row.end[1]});
  if(cancellation){expect(dispatch).not.toHaveBeenCalled();return;}
  await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(1));
  expect(dispatch).toHaveBeenCalledWith("selectPixels",{layerId:"p",target:"pixels",width:64,height:64,expectedImageKey:null,method:row.method,mode:row.mode,path:JSON.stringify(row.path)},editTask);
});

for(const inherited of [false,true])test((inherited?"Inherited":"Own")+" layer protection preserves selection and refuses pixel and mask edits",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const layer={kind:"pixel",id:"p",width:3,height:1,locked:!inherited,mask:{enabled:true,linked:true,width:3,height:1,transform:{x:0,y:0,a:1,b:0,c:0,d:1}}};
  const layers=inherited?[{kind:"group",id:"g",locked:true,children:[layer]}]:[layer];
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));
    fireEvent.keyDown(canvas,{key:"Delete"});
  });
  fireEvent.keyDown(canvas,{key:"a",ctrlKey:true});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledWith("selectPixels",expect.objectContaining({layerId:"p",method:"all"}),editTask));
  expect(editCalls(dispatch)).toEqual([]);
});

for(const kind of ["pixel","group"])for(const sample of fixture.affineMaskTargets)test(kind+" strokes preserve "+sample.name+" coordinates",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const mask={enabled:true,linked:sample.linked,invert:false,width:4,height:4,transform:sample.mask};
  const layer={kind,id:"p",width:4,height:4,children:[],transform:sample.layer,mask};
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[layer]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" paintTarget="mask" brushSize={1} brushOpacity={1} brushColor="#ffffff" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  act(()=>{for(const type of ["pointerdown","pointerup"])canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX:sample.client[0],clientY:sample.client[1]}));});
  await waitFor(()=>expect(editCalls(dispatch)).toHaveLength(1));
  const [command,payload]=editCalls(dispatch)[0]!;
  expect(command).toBe("paintStroke");
  expect(unpressed(payload)).toEqual({layerId:"p",tool:"brush",xs:[sample.point[0],sample.point[0]],ys:[sample.point[1],sample.point[1]]});
});

import patch,{type Operation} from "fast-json-patch";
import { paintStrokeRevisionFixture as revisions } from "@semio-tech/framework-surface-ts/testing/fixtures";
for(const row of revisions.cases)test("active stroke handles target revision "+row.name,async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const props={documentJson:JSON.stringify(revisions.document),assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["paint"]',activeUtility:"paintBrush",brushSize:1,brushOpacity:1,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const view=render(<PixelEditingOverlay {...props}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:50,clientY:50});
  const changed=patch.applyPatch(revisions.document,row.patch as Operation[],true,false).newDocument;
  view.rerender(<PixelEditingOverlay {...props} documentJson={JSON.stringify(changed)} selectionJson={JSON.stringify(row.selected)} activeUtility={row.utility}/>);
  fireEvent.pointerUp(canvas,{pointerId:1,button:0,clientX:50,clientY:50});
  if(row.cancel){await act(async()=>{await new Promise(resolve=>setTimeout(resolve,20));});expect(dispatch.mock.calls.filter(call=>call[0]==="paintStroke")).toEqual([]);}
  else await waitFor(()=>expect(dispatch.mock.calls.filter(call=>call[0]==="paintStroke")).toHaveLength(1));
});

for(const spans of [[],[{start:1,length:2,coverage:128}]])test("restores shared selection "+spans+" across image content updates",async()=>{
  vi.stubGlobal("ResizeObserver",class{observe(){}unobserve(){}disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  const props={documentJson:JSON.stringify({layers:[{kind:"pixel",id:"p",width:3,height:2}]}),assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',pixelSelectionJson:JSON.stringify({layerId:"p",target:"pixels",width:3,height:2,spans}),activeUtility:"select",brushSize:1,brushOpacity:1,brushColor:"#2878dc",paintTarget:"pixels" as const,maskValue:255,camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const view=render(<ControlledPixelEditingOverlay {...props}/>);
  await waitFor(()=>expect(view.container.querySelector("progress")).toBeNull());
  view.rerender(<ControlledPixelEditingOverlay {...props} documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:3,height:2,imageKey:"new-image"}]})} assetExtentsJson='{"new-image":{"width":3,"height":2}}'/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  fireEvent.keyDown(canvas,{key:"d",ctrlKey:true});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledWith("selectPixels",expect.objectContaining({method:"none",expectedImageKey:"new-image"}),editTask));
});

test("refused completed selection does not replace authoritative coverage",{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class{observe(){}unobserve(){}disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn(async()=>({kind:"refused"}));
  const view=render(<ControlledPixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":3,"height":2}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="select" brushSize={1} brushOpacity={1} brushColor="#2878dc" paintTarget="pixels" maskValue={255} camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  fireEvent.keyDown(view.getByRole("application",{name:"Image editor"}),{key:"a",ctrlKey:true});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledWith("selectPixels",{layerId:"p",target:"pixels",width:3,height:2,method:"all",mode:"replace",path:"[]",expectedImageKey:null},editTask));
  expect(view.getByRole("alert").textContent).toContain("could not be applied");
});

test("incoming shared coverage cancels an in-flight brush stroke",async()=>{
  vi.stubGlobal("ResizeObserver",class{observe(){}unobserve(){}disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const props={documentJson:'{"layers":[{"kind":"pixel","id":"p","width":3,"height":2}]}',assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility:"paintBrush",brushSize:1,brushOpacity:1,brushColor:"#2878dc",paintTarget:"pixels" as const,maskValue:255,camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const view=render(<ControlledPixelEditingOverlay {...props}/>),canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  view.rerender(<ControlledPixelEditingOverlay {...props} pixelSelectionJson='{"layerId":"p","target":"pixels","width":3,"height":2,"spans":[]}'/>);
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,20));});
  expect(editCalls(dispatch)).toEqual([]);
});

test("the bucket dispatches ONE parametric fillRegion click and never floods or fills on the host",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:3,height:1,transform:{x:0,y:0,a:1,b:0,c:0,d:1}}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBucket" brushSize={1} brushOpacity={1} brushColor="#ff0000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  await waitFor(()=>expect(dispatch.mock.calls.some(call=>call[0]==="fillRegion")).toBe(true),10_000);
  expectPaintPress("fillRegion", dispatch.mock.calls.find(call=>call[0]==="fillRegion")![1]);
  expect(dispatch.mock.calls.filter(call=>call[0]==="fillRegion")).toEqual([["fillRegion",{layerId:"p",x:1.5,y:0.5,press:expect.any(String)},editTask]]);
  expect(editCalls(dispatch)).toEqual([]);
});

function strokeCanvas(dispatch:ComponentProps<typeof ControlledPixelEditingOverlay>["dispatch"],scope?:ReturnType<typeof createShellScope>){
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const overlay=<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":64,"height":64}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>;
  const view=render(scope?<ShellScopeProvider scope={scope}>{overlay}</ShellScopeProvider>:overlay);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  return canvas;
}
function expectPaintPress(action: string, args: Record<string, unknown>) {
  expect(pressContract.actions).toContain(action);
  expect(args[pressContract.identity]).toEqual(expect.stringMatching(/.+/));
  for (const field of pressContract.absent) expect(args).not.toHaveProperty(field);
}

const strokeCalls=(dispatch:ReturnType<typeof vi.fn>)=>dispatch.mock.calls.filter(call=>call[0]==="paintStroke").map(call=>{
  expectPaintPress("paintStroke", call[1]);
  return call[1] as {phase?:string;press?:string;reason?:string;xs:number[];ys:number[]};
});

test("history waits for a held paint stroke and its commit",async()=>{
  const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"}),events:string[]=[];let finishCommit:()=>void=()=>{};
  const dispatch=vi.fn((action:string)=>{if(action!=="paintStroke")return;events.push("stroke");return new Promise<void>(resolve=>{finishCommit=resolve;});});
  const canvas=strokeCanvas(dispatch,scope);
  fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:50,clientY:50});
  const undo=runAfterReleaseV1(scope.rootRef,async()=>{events.push("undo");});
  await act(async()=>{await Promise.resolve();});expect(events).toEqual([]);
  fireEvent.pointerUp(canvas,{pointerId:1,button:0,clientX:50,clientY:50});
  await waitFor(()=>expect(events).toEqual(["stroke"]));
  await act(async()=>{finishCommit();await undo;});expect(events).toEqual(fixture.historyStrokeOrder);
});

test("history waits for streamed samples and their terminal commit",async()=>{
  const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"}),events:string[]=[];let finishStream:()=>void=()=>{},finishCommit:()=>void=()=>{};
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{
    if(action!=="paintStroke")return;
    if(args?.phase==="stream"){events.push("stream");return new Promise<void>(resolve=>{finishStream=resolve;});}
    events.push("commit");return new Promise<void>(resolve=>{finishCommit=resolve;});
  });
  const canvas=strokeCanvas(dispatch,scope);
  fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:40,clientY:50});
  for(let i=1;i<=16;i++)fireEvent.pointerMove(canvas,{pointerId:1,buttons:1,clientX:40+i,clientY:50});
  expect(events).toEqual(["stream"]);
  const undo=runAfterReleaseV1(scope.rootRef,async()=>{events.push("undo");});
  fireEvent.pointerUp(canvas,{pointerId:1,button:0,clientX:57,clientY:50});
  await act(async()=>{await Promise.resolve();});expect(events).toEqual(["stream"]);
  await act(async()=>{finishStream();await Promise.resolve();});expect(events).toEqual(["stream","commit"]);
  await act(async()=>{finishCommit();await undo;});expect(events).toEqual(fixture.historyStreamOrder);
});

test("history waits for a cancelled stream and its abort",async()=>{
  const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"}),events:string[]=[];let finishStream:()=>void=()=>{},finishAbort:()=>void=()=>{};
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{
    if(action!=="paintStroke")return;
    if(args?.phase==="stream"){events.push("stream");return new Promise<void>(resolve=>{finishStream=resolve;});}
    if(args?.phase==="abort"){events.push("abort");return new Promise<void>(resolve=>{finishAbort=resolve;});}
    events.push("commit");
  });
  const canvas=strokeCanvas(dispatch,scope);fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:40,clientY:50});
  for(let i=1;i<=16;i++)fireEvent.pointerMove(canvas,{pointerId:1,buttons:1,clientX:40+i,clientY:50});
  const undo=runAfterReleaseV1(scope.rootRef,async()=>{events.push("undo");});
  fireEvent.keyDown(canvas,{key:"Escape"});expect(events).toEqual(["stream","abort"]);
  await act(async()=>{finishAbort();await Promise.resolve();});expect(events).toEqual(["stream","abort"]);
  await act(async()=>{finishStream();await undo;});expect(events).toEqual(["stream","abort","undo"]);
});

for(const end of ["escape","cancel","unmount"])test("history resumes when a held stroke ends by "+end,async()=>{
  const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"}),events:string[]=[];const canvas=strokeCanvas(vi.fn(),scope);
  fireEvent.pointerDown(canvas,{pointerId:1,button:0,clientX:50,clientY:50});
  const undo=runAfterReleaseV1(scope.rootRef,async()=>{events.push("undo");});
  await act(async()=>{await Promise.resolve();});expect(events).toEqual([]);
  if(end==="escape")fireEvent.keyDown(canvas,{key:"Escape"});
  else if(end==="cancel")fireEvent.pointerCancel(canvas,{pointerId:1});
  else cleanup();
  await act(async()=>{await undo;});expect(events).toEqual(["undo"]);
});

test("the keyboard focused image editor has a visible focus edge and instructions",()=>{
  const canvas=strokeCanvas(vi.fn());canvas.focus();
  expect(document.activeElement).toBe(canvas);
  expect(canvas.getAttribute("aria-label")).toBe(fixture.editorFocus.name);
  expect(canvas.getAttribute("aria-description")).toContain("Arrows");
  expect(canvas.classList.contains("outline-none")).toBe(false);
  for(const token of fixture.editorFocus.tokens)expect(canvas.classList.contains(token)).toBe(true);
});

test("a confirmed cancellation releases the editor without an error",async()=>{
  const dispatch=vi.fn().mockResolvedValueOnce({kind:"refused",reason:"not-applied",detail:"interactive-job.cancelled"}).mockResolvedValueOnce({kind:"applied"});
  const canvas=strokeCanvas(dispatch);
  fireEvent.keyDown(canvas,{key:"Enter",code:"Enter"});
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1));
  await waitFor(()=>expect(document.body.textContent).toContain(fixture.editCancelled));
  expect(document.querySelector('[role="alert"]')).toBeNull();
  fireEvent.keyDown(canvas,{key:"Enter",code:"Enter"});
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(2));
});

for(const moves of [1,20])test(`locking an admitted brush stroke with ${moves} moves reports and retires it`,async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);
  const scene=(locked:boolean)=><PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:100,height:100,locked}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>;
  const view=render(scene(false)),canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};canvas.hasPointerCapture=()=>false;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));for(let i=1;i<=moves;i++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+i,clientY:50}));});
  view.rerender(scene(true));
  act(()=>canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:22+moves,clientY:50})));
  await waitFor(()=>expect(view.getByText("This layer is locked. Unlock it to edit its pixels")).toBeTruthy());
  const strokes=strokeCalls(dispatch);expect(strokes.map(row=>row.phase)).toEqual(moves===20?["stream","abort"]:[]);
  if(moves===20)expect(strokes[1]!.press).toBe(strokes[0]!.press);
});

for(const outcome of fixture.streamRefusals)test(`a ${outcome.kind} stream cannot commit a shortened stroke`,async()=>{
  let settle!:(value:unknown)=>void;
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>action==="paintStroke"&&args?.phase==="stream"?new Promise(resolve=>{settle=resolve;}):Promise.resolve({kind:"applied"}));
  const canvas=strokeCanvas(dispatch);
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));for(let i=1;i<=20;i++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+i,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:42,clientY:50}));});
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream"]);
  await act(async()=>settle(outcome));
  await waitFor(()=>expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream","abort"]));
  expect(strokeCalls(dispatch)[1]!.press).toBe(strokeCalls(dispatch)[0]!.press);
  expect(document.body.textContent).toContain("The edit could not be applied");
});

test("a pending streamed release blocks another press until it commits",async()=>{
  let settle!:(value:unknown)=>void;
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>action==="paintStroke"&&args?.phase==="stream"?new Promise(resolve=>{settle=resolve;}):Promise.resolve({kind:"applied"}));
  const canvas=strokeCanvas(dispatch);
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));for(let i=1;i<=20;i++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+i,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:42,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:2,button:0,clientX:30,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:2,button:0,clientX:30,clientY:50}));});
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream"]);
  await act(async()=>settle({kind:"applied"}));
  await waitFor(()=>expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream","commit"]));
  expect(strokeCalls(dispatch)[1]!.press).toBe(strokeCalls(dispatch)[0]!.press);
});

test("unmount aborts a pending streamed release",async()=>{
  let settle!:(value:unknown)=>void;
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>action==="paintStroke"&&args?.phase==="stream"?new Promise(resolve=>{settle=resolve;}):Promise.resolve({kind:"applied"}));
  const canvas=strokeCanvas(dispatch);
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));for(let i=1;i<=20;i++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+i,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:42,clientY:50}));});
  cleanup();await act(async()=>settle({kind:"applied"}));
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream","abort"]);
  expect(strokeCalls(dispatch)[1]!.press).toBe(strokeCalls(dispatch)[0]!.press);
});

test("a long brush stroke streams batches under one press and commits the rest",async()=>{
  const dispatch=vi.fn(),canvas=strokeCanvas(dispatch);
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));
    for(let step=1;step<=40;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:61,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(3),10_000);
  const strokes=strokeCalls(dispatch);
  expect(strokes.map(args=>args.phase)).toEqual(["stream","stream","commit"]);
  expect(new Set(strokes.map(args=>args.press)).size).toBe(1);
  expect(strokes[0]!.press).toMatch(/^paint:/);
  expect(strokes.map(args=>args.xs.length)).toEqual([16,16,10]);
  const xs=strokes.flatMap(args=>args.xs);
  expect(xs).toEqual([...xs].sort((a,b)=>a-b));
  expect(new Set(xs).size).toBe(42);
});

test("a cancelled streamed stroke aborts its press and a short stroke stays one dispatch",async()=>{
  const dispatch=vi.fn(),canvas=strokeCanvas(dispatch);
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));
    for(let step=1;step<=20;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointercancel",{bubbles:true,pointerId:1,button:0,clientX:41,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(2),10_000);
  const [stream,abort]=strokeCalls(dispatch);
  expect([stream!.phase,abort!.phase,abort!.reason]).toEqual(["stream","abort","captureLost"]);
  expect(abort!.press).toBe(stream!.press);
  expect(abort!.xs).toEqual([]);
  dispatch.mockClear();
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:2,button:0,clientX:20,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:2,button:0,clientX:24,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:2,button:0,clientX:28,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1),10_000);
  expect(unpressed(strokeCalls(dispatch)[0]!)).toEqual({layerId:"p",tool:"brush",xs:[2,6,10],ys:[32,32,32]});
});
test("the editing surface exposes one image editor and leaves controls to shell chrome",()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){}disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div");
  const view=render(<PixelEditingOverlay
    documentJson='{"layers":[{"kind":"pixel","id":"p","width":16,"height":16}]}'
    assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]'
    activeUtility="select" brushSize={1} brushOpacity={1} brushColor="#000000"
    camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}}
    dispatch={vi.fn()} onWheel={()=>{}} onCameraChange={()=>{}}
  />);
  expect(view.getByRole("application",{name:"Image editor"})).toBeTruthy();
  expect(view.container.querySelector('[role="toolbar"], section, select, button, input')).toBeNull();
});


test("a utility generation change aborts an in-flight brush before release",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);
  let generation=1;
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":100,"height":100}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" readUtility={()=>({value:generation===1?null:"panCanvas",generation})} brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const input=view.getByRole("application",{name:"Image editor"});input.setPointerCapture=()=>{};input.hasPointerCapture=()=>false;
  await act(async()=>{for(const phase of ["pointerdown","pointerup"])input.dispatchEvent(new PointerEvent(phase,{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  expect(editCalls(dispatch)).toHaveLength(1);dispatch.mockClear();
  act(()=>{input.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:2,button:0,clientX:50,clientY:50}));});
  generation=2;
  act(()=>{input.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:2,button:0,clientX:55,clientY:55}));});
  expect(editCalls(dispatch)).toEqual([]);
});


for(const stage of ["submitted","written"])test("an app tool change cancels an in-flight brush when "+stage,async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);
  let generation=1,revision=0;
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":100,"height":100}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" readUtility={()=>({value:null,generation:0})} readTool={()=>({value:generation===1?"paintBrush":"paintEraser",generation,revision})} brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const input=view.getByRole("application",{name:"Image editor"});input.setPointerCapture=()=>{};input.hasPointerCapture=()=>false;
  act(()=>{input.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  if(stage==="submitted")revision++;else generation++;
  act(()=>{input.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:55,clientY:55}));});
  expect(editCalls(dispatch)).toEqual([]);
});


for(const [activeUtility,tool] of [["paintBrush","brush"],["paintEraser","eraser"]])test("a settled app tool commits a "+tool+" gesture",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":100,"height":100}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility={activeUtility!} readUtility={()=>({value:null,generation:0})} readTool={()=>({value:activeUtility!,generation:1,revision:1,pending:false})} brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const input=view.getByRole("application",{name:"Image editor"});input.setPointerCapture=()=>{};input.hasPointerCapture=()=>false;
  await act(async()=>{for(const phase of ["pointerdown","pointermove","pointerup"])input.dispatchEvent(new PointerEvent(phase,{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  expect(editCalls(dispatch)).toHaveLength(1);expect(editCalls(dispatch)[0]![1]).toMatchObject({layerId:"p",tool});
});


test("an app tool submission aborts a streamed brush gesture",()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);
  let revision=0;
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":100,"height":100}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" readUtility={()=>({value:null,generation:0})} readTool={()=>({value:"paintBrush",generation:1,revision})} brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const input=view.getByRole("application",{name:"Image editor"});input.setPointerCapture=()=>{};input.hasPointerCapture=()=>false;
  act(()=>{input.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));for(let i=1;i<=20;i++)input.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+i,clientY:50}));revision++;input.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:42,clientY:50}));});
  const strokes=strokeCalls(dispatch);expect(strokes.map(row=>row.phase)).toEqual(["stream","abort"]);expect(strokes[1]!.press).toBe(strokes[0]!.press);
});

test("a brush press selects an eligible layer when selection is empty",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const scene=(selectionJson:string)=>(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":2,"height":1,"imageKey":"source"}]}' assetsJson='{}' assetExtentsJson='{"source":{"width":2,"height":1}}' selectionJson={selectionJson} activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const view=render(scene('[]'));
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};canvas.hasPointerCapture=()=>false;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  expect(dispatch.mock.calls.some(call=>call[0]==="interactionSelect")).toBe(true);
  view.rerender(scene('["p"]'));
  act(()=>canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50})));
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1));
  expect(strokeCalls(dispatch)[0]!.xs.length).toBeGreaterThan(0);
});

for(const row of fixture.maskTools)test("mask "+row.utility+" routes its pointer seed",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"),dispatch=vi.fn();
  host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:2,height:2,mask:{enabled:true,linked:true,width:2,height:2}}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility={row.utility} paintTarget="mask" brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};
  expect(canvas.className).not.toContain("pointer-events-none");
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  await waitFor(()=>expect(dispatch.mock.calls.map(([command,args,task])=>[command,unpressed(args),task])).toContainEqual([row.command,row.args,editTask]));
});

for(const row of fixture.maskSampleCases)test("mask Sample Color reads "+row.name,async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){}});
  const pixel=Uint8ClampedArray.from(row.rgba),encoded=await sharp(Buffer.from(row.rgba),{raw:{width:1,height:1,channels:4}}).png().toBuffer();
  const decoded=await sharp(encoded).ensureAlpha().raw().toBuffer();
  expect([...decoded]).toEqual(row.rgba);
  vi.stubGlobal("createImageBitmap",vi.fn(async()=>({width:1,height:1,close:vi.fn()})));
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockImplementation(function(this:HTMLCanvasElement){return this.width===1&&this.height===1?{drawImage:vi.fn(),getImageData:()=>({data:pixel})} as unknown as CanvasRenderingContext2D:null;} as HTMLCanvasElement["getContext"]);
  const host=document.createElement("div"),dispatch=vi.fn();host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:1,height:1,mask:{enabled:true,linked:true,width:1,height:1,...("blank" in row&&row.blank?{}:{imageKey:"mask"})}}]})} assetsJson={JSON.stringify({mask:{mime:"image/png",data:encoded.toString("base64")}})} assetExtentsJson='{"mask":{"width":1,"height":1}}' selectionJson='["p"]' activeUtility="sampleColor" paintTarget="mask" brushSize={1} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledWith("setMaskValue",{value:row.coverage}));
  expect(dispatch).not.toHaveBeenCalledWith("setBrushColor",expect.anything());
});

test("a brush stroke keeps its canvas size, draws once per frame and only the new segment",async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const frames:FrameRequestCallback[]=[];
  vi.stubGlobal("requestAnimationFrame",(callback:FrameRequestCallback)=>frames.push(callback));
  vi.stubGlobal("cancelAnimationFrame",()=>{});
  const paint=()=>{for(const frame of frames.splice(0))frame(0);};
  const context={setTransform:vi.fn(),clearRect:vi.fn(),translate:vi.fn(),scale:vi.fn(),transform:vi.fn(),setLineDash:vi.fn(),beginPath:vi.fn(),moveTo:vi.fn(),lineTo:vi.fn(),stroke:vi.fn(),strokeRect:vi.fn(),drawImage:vi.fn(),createImageData:(width:number,height:number)=>({width,height,data:new Uint8ClampedArray(width*height*4)}),putImageData:vi.fn()};
  const canvas=strokeCanvas(vi.fn());
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(context as never);
  const resized=vi.spyOn(HTMLCanvasElement.prototype,"width","set");
  paint();
  const sized=resized.mock.calls.length;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));});
  act(paint);
  for(const count of [3,2]) {
    context.putImageData.mockClear();context.clearRect.mockClear();
    const from=count===3?0:3;
    act(()=>{for(let step=from+1;step<=from+count;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));});
    expect(context.putImageData).not.toHaveBeenCalled();
    act(paint);
    expect(context.putImageData).toHaveBeenCalledTimes(1);
    const [,,,x,,width,height]=context.putImageData.mock.calls[0] as [unknown,number,number,number,number,number,number];
    expect(x).toBeGreaterThanOrEqual(2+from);
    expect(width).toBeLessThanOrEqual(count+1);
    expect(height).toBeLessThanOrEqual(2);
    expect(context.clearRect).not.toHaveBeenCalled();
    expect(context.lineTo).not.toHaveBeenCalled();
  }
  expect(resized.mock.calls.length).toBe(sized);
});

function recordingContexts(){
  const puts=new Map<HTMLCanvasElement,{data:Uint8ClampedArray;rect:number[]}[]>();
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockImplementation(function(this:HTMLCanvasElement){
    const canvas=this;
    return {setTransform(){},clearRect(){},translate(){},scale(){},transform(){},setLineDash(){},beginPath(){},moveTo(){},lineTo(){},stroke(){},strokeRect(){},drawImage(){},createImageData:(width:number,height:number)=>({width,height,data:new Uint8ClampedArray(width*height*4)}),putImageData:(image:{data:Uint8ClampedArray},_x:number,_y:number,...rect:number[])=>{const known=puts.get(canvas)??[];known.push({data:image.data.slice(),rect});puts.set(canvas,known);}} as unknown as CanvasRenderingContext2D;
  } as unknown as HTMLCanvasElement["getContext"]);
  return puts;
}

test("a retouch stroke shows the layer's real pixels and keeps the layers above above it",{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const puts=recordingContexts(),side=16,raw=Buffer.from(Array.from({length:side*side},(_,at)=>[at%side*16,Math.floor(at/side)*16,90,at%side<4?0:255]).flat());
  const png=(await sharp(raw,{raw:{width:side,height:side,channels:4}}).png().toBuffer()).toString("base64");
  const documentJson=JSON.stringify({layers:[{kind:"pixel",id:"p",width:side,height:side,imageKey:"a"},{kind:"pixel",id:"top",width:side,height:side,imageKey:"a",blendMode:"multiply",opacity:0.5}]});
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:16,height:16} as DOMRect);
  const previews=vi.fn(),dispatch=vi.fn();
  const view=render(<PixelEditingOverlay documentJson={documentJson} assetsJson={JSON.stringify({a:{mime:"image/png",data:png}})} assetExtentsJson="{}" selectionJson='["p"]' activeUtility="retouchSmudge" brushSize={4} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onPreview={previews} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const surface=view.getByRole("application",{name:"Image editor"});surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const live=()=>view.container.querySelector<HTMLCanvasElement>("[data-live-stroke]")!;
  const pointer=(type:string,clientX:number)=>act(()=>{surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX,clientY:8}));});
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,100));});
  pointer("pointerdown",2);
  await waitForWithin(()=>expect(puts.get(live())?.length).toBeGreaterThan(0),3000);
  expect([...puts.get(live())![0]!.data]).toEqual([...raw]);
  expect(previews).toHaveBeenLastCalledWith({hidden:["p","top"],punched:null});
  expect(view.container.querySelectorAll("[data-live-above]")).toHaveLength(1);
  expect(view.container.querySelector<HTMLCanvasElement>("[data-live-above]")!.style.mixBlendMode).toBe("multiply");
  pointer("pointermove",10);
  await waitForWithin(()=>expect(puts.get(live())!.at(-1)!.data.some((value,at)=>at%4===3&&value<raw[at]!)).toBe(true),3000);
  pointer("pointerup",10);
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,100));});
  expect(view.container.querySelectorAll("[data-live-above]")).toHaveLength(1);
  await waitForWithin(()=>expect(previews).toHaveBeenLastCalledWith({hidden:[],punched:null}),3000);
  await waitForWithin(()=>expect(view.container.querySelectorAll("[data-live-above]")).toHaveLength(0),3000);
  expect(dispatch.mock.calls.some(call=>call[0]==="retouchStroke")).toBe(true);
});

test("a retouch stroke under a mask, a group and an adjustment previews the document's own composite",{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const puts=recordingContexts(),side=16,solid=(rgba:number[])=>Uint8Array.from({length:side*side*4},(_,at)=>rgba[at%4]!);
  const images={ground:solid([10,20,30,255]),p:Uint8Array.from({length:side*side*4},(_,at)=>[(at>>2)%side*16,Math.floor((at>>2)/side)*16,90,255][at%4]!),m:solid([128,128,128,255])};
  const assets=Object.fromEntries(await Promise.all(Object.entries(images).map(async([key,pixels])=>[key,{mime:"image/png",data:(await sharp(Buffer.from(pixels),{raw:{width:side,height:side,channels:4}}).png().toBuffer()).toString("base64")}])));
  const identity={x:0,y:0,a:1,b:0,c:0,d:1},centre={...identity,x:8,y:8},layer=(id:string,extra:object={})=>({kind:"pixel",id,visible:true,opacity:1,blendMode:"normal",width:side,height:side,imageKey:id,transform:centre,...extra});
  const layers=[layer("ground"),{kind:"group",id:"g",visible:true,opacity:1,blendMode:"normal",transform:identity,children:[layer("p",{mask:{enabled:true,linked:true,invert:false,imageKey:"m",transform:identity}})]},{kind:"adjustment",id:"a",visible:true,opacity:1,blendMode:"normal",transform:identity,adjustmentKind:"brightnessContrast",params:{brightness:0.2,contrast:0}}];
  const documentJson=JSON.stringify({canvas:{x:0,y:0,width:side,height:side},layers});
  const before=new RasterStackJob({layers:layers as never,images:Object.fromEntries(Object.entries(images).map(([key,pixels])=>[key,{width:side,height:side,pixels}])),canvas:{x:0,y:0,width:side,height:side}});
  while(!before.advance(1048576).done);
  const shown=before.result().image.pixels;
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:16,height:16} as DOMRect);
  const previews=vi.fn(),dispatch=vi.fn();
  const view=render(<PixelEditingOverlay documentJson={documentJson} assetsJson={JSON.stringify(assets)} assetExtentsJson="{}" selectionJson='["p"]' activeUtility="retouchSmudge" brushSize={4} brushOpacity={1} brushColor="#000000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onPreview={previews} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const surface=view.getByRole("application",{name:"Image editor"});surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const region=()=>view.container.querySelector<HTMLCanvasElement>("[data-live-region]")!;
  const pointer=(type:string,clientX:number)=>act(async()=>{surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX,clientY:8}));});
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,100));});
  await pointer("pointerdown",2);
  await pointer("pointermove",10);
  await waitForWithin(()=>expect(puts.get(region())?.length).toBeGreaterThan(0),3000);
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,50));});
  const tile=puts.get(region())!.at(-1)!.data,row=(data:Uint8Array|Uint8ClampedArray,y:number)=>Array.from(data.slice(y*side*4,(y+1)*side*4));
  expect(row(tile,15)).toEqual(row(shown,15));
  expect(row(tile,0)).not.toEqual(row(shown,0));
  expect(view.container.querySelectorAll("[data-live-above]")).toHaveLength(0);
  expect(previews).not.toHaveBeenCalled();
  await pointer("pointerup",10);
  expect(dispatch.mock.calls.some(call=>call[0]==="retouchStroke")).toBe(true);
});

test("a finished eraser stroke is drawn into its layer, showing what lies beneath under the layers above",{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const puts=recordingContexts(),side=16,solid=(rgba:number[])=>Uint8Array.from({length:side*side*4},(_,at)=>rgba[at%4]!);
  const images={ground:solid([10,20,30,255]),p:solid([200,100,50,255]),top:solid([128,128,128,255])};
  const assets=Object.fromEntries(await Promise.all(Object.entries(images).map(async([key,pixels])=>[key,{mime:"image/png",data:(await sharp(Buffer.from(pixels),{raw:{width:side,height:side,channels:4}}).png().toBuffer()).toString("base64")}])));
  const centre={x:8,y:8,a:1,b:0,c:0,d:1},layer=(id:string,extra:object={})=>({kind:"pixel",id,visible:true,opacity:1,blendMode:"normal",width:side,height:side,imageKey:id,transform:centre,...extra});
  const documentJson=JSON.stringify({canvas:{x:0,y:0,width:side,height:side},presses:{},layers:[layer("ground"),layer("p"),layer("top",{blendMode:"multiply"})]});
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:16,height:16} as DOMRect);
  const dispatch=vi.fn(()=>new Promise<unknown>(()=>{}));
  const view=render(<PixelEditingOverlay documentJson={documentJson} assetsJson={JSON.stringify(assets)} assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintEraser" brushSize={4} brushOpacity={1} brushColor="#000000" camera={{current:{x:8,y:8,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const surface=view.getByRole("application",{name:"Image editor"});surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const pointer=(type:string,clientX:number)=>act(()=>{surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX,clientY:8}));});
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,200));});
  pointer("pointerdown",4);pointer("pointermove",12);pointer("pointerup",12);
  const held=view.container.querySelector<HTMLCanvasElement>("[data-pending-strokes]")!;
  const tile=puts.get(held)!.at(-1)!.data,at=(x:number,y:number)=>Array.from(tile.slice((y*side+x)*4,(y*side+x)*4+4));
  const under=(value:number)=>Math.round(value*128/255);
  expect(at(8,8)).toEqual([under(10),under(20),under(30),255]);
  expect(at(8,1)).toEqual([under(200),under(100),under(50),255]);
  expect(view.container.querySelectorAll("[data-held-previews] canvas")).toHaveLength(0);
  const props={documentJson,assetsJson:JSON.stringify(assets),assetExtentsJson:"{}",selectionJson:'["p"]',brushSize:4,brushOpacity:1,brushColor:"#000000",camera:{current:{x:8,y:8,zoom:1}},container:{current:host},dispatch,onPreview:()=>{},onWheel:()=>{},onCameraChange:()=>{}};
  view.rerender(<PixelEditingOverlay {...props} activeUtility="retouchSmudge"/>);
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,200));});
  pointer("pointerdown",4);pointer("pointermove",5);
  const region=view.container.querySelector<HTMLCanvasElement>("[data-live-region]")!;
  await waitForWithin(()=>expect(puts.get(region)?.length).toBeGreaterThan(0),3000);
  const smudged=puts.get(region)!.at(-1)!.data;
  expect(Array.from(smudged.slice((8*side+11)*4,(8*side+11)*4+4))).toEqual([under(10),under(20),under(30),255]);
  pointer("pointerup",5);
  view.rerender(<PixelEditingOverlay {...props} activeUtility="text" suspended/>);
  expect(view.queryByRole("application")).toBeNull();
  expect(view.container.querySelector<HTMLCanvasElement>("[data-pending-strokes]")).toBe(held);
  expect(held.width).toBe(side);
});

test("a brush stroke past the sample cap keeps its beginning in the preview and in what it sends",{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){}unobserve(){} disconnect(){}});
  const puts=recordingContexts(),dispatch=vi.fn();
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:64,height:64} as DOMRect);
  const view=render(<PixelEditingOverlay documentJson='{"layers":[{"kind":"pixel","id":"p","width":64,"height":64}]}' assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" brushSize={3} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>);
  const surface=view.getByRole("application",{name:"Image editor"});surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const pointer=(type:string,clientX:number,clientY:number)=>surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX,clientY}));
  await act(async()=>{pointer("pointerdown",4,4);});
  await act(async()=>{for(let step=0;step<2600;step++)pointer("pointermove",8+step%48,8+Math.floor(step/48)%48);});
  const live=view.container.querySelector<HTMLCanvasElement>("[data-live-stroke]")!;
  await waitFor(()=>expect(puts.get(live)?.length).toBeGreaterThan(0));
  expect(puts.get(live)!.at(-1)!.data[(4*64+4)*4+3]).toBe(255);
  await act(async()=>{pointer("pointerup",20,20);});
  const sent=dispatch.mock.calls.filter(call=>call[0]==="paintStroke").map(call=>call[1] as {xs:number[];phase?:string});
  expect(sent.at(-1)!.phase).toBe("commit");
  expect(sent.reduce((count,part)=>count+part.xs.length,0)).toBeGreaterThan(2600);
  expect(sent[0]!.xs[0]).toBe(4);
});

import gestures from "../🧫️fixtures/🖌️tool-gestures/🔣️.json";

function toolCanvas(activeUtility:string,extra:Partial<ComponentProps<typeof ControlledPixelEditingOverlay>>={}){
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch=vi.fn();
  const props={documentJson:gestures.documentJson,assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility,brushSize:8,brushOpacity:1,brushColor:"#2878dc",paintTools:gestures.paintTools as never,camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{},...extra};
  const view=render(<PixelEditingOverlay {...props}/>);
  const canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  const pointer=(type:string,[clientX,clientY]:number[],altKey=false)=>act(()=>{canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX,clientY,altKey}));});
  const drag=()=>{pointer("pointerdown",gestures.drag.from);pointer("pointermove",gestures.drag.to);pointer("pointerup",gestures.drag.to);};
  return {view,canvas,dispatch,pointer,drag,rerender:(next:Partial<typeof props>)=>view.rerender(<PixelEditingOverlay {...props} {...next}/>)};
}
const sent=(dispatch:ReturnType<typeof vi.fn>,action:string)=>dispatch.mock.calls.filter(call=>call[0]===action).map(call=>unpressed(call[1] as Record<string,unknown>));

test("a gradient drag dispatches one command on release",async()=>{
  const {dispatch,drag}=toolCanvas("paintGradient");drag();
  await waitFor(()=>expect(sent(dispatch,"paintGradient")).toEqual([gestures.gradient]));
});

for(const abort of ["escape","blur","capture","tool"])test(`an aborted gradient drag (${abort}) dispatches nothing`,async()=>{
  const {canvas,dispatch,pointer,rerender}=toolCanvas("paintGradient");
  pointer("pointerdown",gestures.drag.from);pointer("pointermove",gestures.drag.to);
  if(abort==="escape")fireEvent.keyDown(canvas,{key:"Escape"});
  else if(abort==="blur")fireEvent.blur(canvas);
  else if(abort==="capture")act(()=>{canvas.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:1}));});
  else rerender({activeUtility:"paintPencil"});
  pointer("pointerup",gestures.drag.to);
  expect(dispatch).not.toHaveBeenCalled();
});

test("the keyboard gradient moves start and end and Escape discards it",async()=>{
  const {canvas,dispatch}=toolCanvas("paintGradient");
  for(const key of ["Enter","Enter","ArrowRight","Escape","Enter","Enter","Enter"])fireEvent.keyDown(canvas,{key});
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.keyDown(canvas,{key:"ArrowRight",shiftKey:true});fireEvent.keyDown(canvas,{key:"Enter"});
  await waitFor(()=>expect(sent(dispatch,"paintGradient")).toEqual([{layerId:"p",shape:"radial",startX:32,startY:32,endX:42,endY:32,dither:false}]));
});

test("Alt-click sets the clone source once and the offset stays aligned",async()=>{
  const {view,dispatch,pointer,drag}=toolCanvas("retouchClone");
  pointer("pointerdown",gestures.clone.source,true);pointer("pointerup",gestures.clone.source,true);
  await waitFor(()=>expect(view.container.querySelector<SVGPathElement>("[data-source-cursor]")!.style.display).toBe(""));
  expect(dispatch).not.toHaveBeenCalled();
  drag();
  await waitFor(()=>expect(sent(dispatch,"retouchStroke")).toEqual(gestures.clone.strokes.slice(0,1)));
  await act(async()=>{});
  drag();
  await waitFor(()=>expect(sent(dispatch,"retouchStroke")).toEqual(gestures.clone.strokes));
});

for(const utility of ["retouchClone","retouchHeal"])test(`touch source picking for ${utility} retries a cancelled touch and paints from the chosen point`,async()=>{
  const {view,canvas,dispatch}=toolCanvas(utility);const button=view.getByRole("button",{name:"Choose source point"});
  const inverse=mat2d.fromTranslation(mat2d.create(),[-18,-18]),source=vec2.transformMat2d(vec2.create(),gestures.clone.source as [number,number],inverse),destination=vec2.transformMat2d(vec2.create(),gestures.drag.from as [number,number],inverse);
  expect([source[0]-destination[0],source[1]-destination[1]]).toEqual([gestures.clone.strokes[0]!.offsetX,gestures.clone.strokes[0]!.offsetY]);
  fireEvent.click(button);expect(button.getAttribute("aria-pressed")).toBe("true");expect(view.getByText("Tap the image to choose a source point. Escape cancels.")).toBeTruthy();
  const touch=(type:string,point:number[],pointerId=1)=>act(()=>{canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerType:"touch",pointerId,button:0,clientX:point[0],clientY:point[1]}));});
  touch("pointerdown",gestures.clone.source);touch("pointercancel",gestures.clone.source);expect(button.getAttribute("aria-pressed")).toBe("true");
  expect(dispatch).not.toHaveBeenCalled();touch("pointerdown",gestures.clone.source);touch("pointerup",gestures.clone.source);
  expect(button.getAttribute("aria-pressed")).toBe("false");expect(view.getByText("Source point set")).toBeTruthy();expect(dispatch).not.toHaveBeenCalled();
  touch("pointerdown",gestures.drag.from);touch("pointermove",gestures.drag.to);touch("pointerup",gestures.drag.to);await waitFor(()=>expect(sent(dispatch,"retouchStroke")).toEqual([{...gestures.clone.strokes[0],kind:utility==="retouchClone"?"clone":"heal"}]));
});

test("source pick Escape, button cancellation and tool replacement never create a source",async()=>{
  const {view,canvas,dispatch,drag,rerender}=toolCanvas("retouchClone");let button=view.getByRole("button",{name:"Choose source point"});
  fireEvent.click(button);fireEvent.keyDown(canvas,{key:"Escape"});expect(button.getAttribute("aria-pressed")).toBe("false");drag();expect(dispatch).not.toHaveBeenCalled();expect(view.getByText(gestures.notices.noSource)).toBeTruthy();
  fireEvent.click(button);fireEvent.keyDown(button,{key:"Escape"});expect(button.getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(button);fireEvent.click(button);expect(button.getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(button);rerender({activeUtility:"retouchHeal"});button=view.getByRole("button",{name:"Choose source point"});expect(button.getAttribute("aria-pressed")).toBe("false");drag();expect(dispatch).not.toHaveBeenCalled();
});

test("source picking refuses an outdated tool generation and can be rearmed",()=>{
  let revision=1;const {view,canvas,dispatch,drag}=toolCanvas("retouchClone",{readUtility:()=>({value:null,generation:0}),readTool:()=>({value:"retouchClone",generation:1,revision})});
  const button=view.getByRole("button",{name:"Choose source point"});fireEvent.click(button);revision++;
  act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerType:"touch",pointerId:1,button:0,clientX:68,clientY:68}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerType:"touch",pointerId:1,button:0,clientX:68,clientY:68}));});
  expect(button.getAttribute("aria-pressed")).toBe("false");drag();expect(dispatch).not.toHaveBeenCalled();expect(view.getByText(gestures.notices.noSource)).toBeTruthy();
});

test("a second touch cancels the tentative source but keeps the picker ready",()=>{
  const {view,canvas,dispatch,drag}=toolCanvas("retouchClone");const button=view.getByRole("button",{name:"Choose source point"});fireEvent.click(button);
  const touch=(type:string,pointerId:number,x:number)=>act(()=>{canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerType:"touch",pointerId,button:0,clientX:x,clientY:68}));});
  touch("pointerdown",1,68);touch("pointerdown",2,75);touch("pointerup",2,75);touch("pointerup",1,68);expect(button.getAttribute("aria-pressed")).toBe("true");fireEvent.click(button);drag();expect(dispatch).not.toHaveBeenCalled();expect(view.getByText(gestures.notices.noSource)).toBeTruthy();
});

for(const reason of ["blur","capture"])test(`source picking discards a touch on ${reason} and permits retry`,()=>{
  const {view,canvas,dispatch,drag}=toolCanvas("retouchClone");const button=view.getByRole("button",{name:"Choose source point"});fireEvent.click(button);
  const touch=(type:string)=>act(()=>{canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerType:"touch",pointerId:1,button:0,clientX:68,clientY:68}));});
  touch("pointerdown");if(reason==="blur")fireEvent.blur(canvas);else touch("lostpointercapture");touch("pointerup");
  expect(button.getAttribute("aria-pressed")).toBe("true");fireEvent.click(button);drag();expect(dispatch).not.toHaveBeenCalled();expect(view.getByText(gestures.notices.noSource)).toBeTruthy();
});

test("S sets the heal source at the pixel cursor",async()=>{
  const {canvas,dispatch}=toolCanvas("retouchHeal");
  fireEvent.keyDown(canvas,{key:"s"});fireEvent.keyDown(canvas,{key:"ArrowRight"});fireEvent.keyDown(canvas,{key:"Enter"});
  await waitFor(()=>expect(sent(dispatch,"retouchStroke")).toEqual([{layerId:"p",kind:"heal",offsetX:-1,offsetY:0,range:"shadows",xs:[33.5,33.5],ys:[32.5,32.5]}]));
});

test("the keyboard stamps a dodge stroke and the pencil paints through paintStroke",async()=>{
  const dodge=toolCanvas("retouchDodge");fireEvent.keyDown(dodge.canvas,{key:"Enter"});
  await waitFor(()=>expect(sent(dodge.dispatch,"retouchStroke")).toEqual([gestures.keyboardDodge]));
  cleanup();
  const pencil=toolCanvas("paintPencil");pencil.drag();
  await waitFor(()=>expect(sent(pencil.dispatch,"paintStroke")).toEqual([gestures.pencil]));
  expect(pencil.view.container.querySelector("[data-brush-cursor]")!.getAttribute("r")).toBe("4");
});

for(const [utility,extra,notice] of [
  ["retouchSmudge",{paintTarget:"mask" as const,documentJson:'{"layers":[{"kind":"pixel","id":"p","width":64,"height":64,"mask":{"width":64,"height":64}}]}'},gestures.notices.pixelsOnly],
  ["paintPencil",{documentJson:gestures.lockedJson},gestures.notices.locked],
  ["paintGradient",{documentJson:gestures.lockedJson},gestures.notices.locked],
  ["retouchClone",{},gestures.notices.noSource],
] as const)test(`${utility} refuses with "${notice}"`,()=>{
  const {view,dispatch,drag}=toolCanvas(utility,extra);drag();
  expect(view.getByText(notice)).toBeTruthy();
  expect(dispatch).not.toHaveBeenCalled();
});

test("keys the editor handles are claimed from the shell's app keybindings",async()=>{
  const {canvas}=toolCanvas("paintBrush");
  for(const key of gestures.claimedKeys)await act(async()=>{expect(fireEvent.keyDown(canvas,key),JSON.stringify(key)).toBe(false);});
});

import snapping from "../../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧲️snapping/🧪️tests/🧫️fixtures/🔣️.json";
import {unlessHeld,viewSnapper} from "../../../📏️view-aids/🟦️.tsx";

for(const row of snapping.views)test("snap view: "+row.name,()=>{
  const actual=unlessHeld(viewSnapper(JSON.stringify(row.document),"{}",row.selected,{rulers:false,autoSelect:false,...row.aids},row.zoom),row.held)([row.point[0]!,row.point[1]!]);
  expect(actual[0]).toBeCloseTo(row.expected[0]!,9);
  expect(actual[1]).toBeCloseTo(row.expected[1]!,9);
});


for(const row of spaceTools)test(`${row.utility} Space tap activates only on release`,async()=>{
  const {canvas,dispatch}=toolCanvas(row.utility);
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  await act(async()=>{});
  expect(sent(dispatch,row.action)).toEqual([expect.objectContaining(row.expected)]);
});
for(const utility of ["paintBucket","selectMarquee"])test(`${utility} Space drag pans without invoking the tool`,()=>{
  const camera=vi.fn();
  const {canvas,dispatch,pointer}=toolCanvas(utility,{onCameraChange:camera});
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});
  pointer("pointerdown",[50,50]);pointer("pointermove",[60,60]);pointer("pointerup",[60,60]);
  fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  expect(camera).toHaveBeenCalled();
  expect(dispatch).not.toHaveBeenCalled();
});


test("Space applies a keyboard gradient at its end",async()=>{
  const {canvas,dispatch}=toolCanvas("paintGradient");
  fireEvent.keyDown(canvas,{key:"Enter"});fireEvent.keyDown(canvas,{key:"Enter"});fireEvent.keyDown(canvas,{key:"ArrowRight"});
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  await act(async()=>{});
  expect(sent(dispatch,"paintGradient")).toEqual([{layerId:"p",shape:"radial",startX:32,startY:32,endX:33,endY:32,dither:false}]);
});

test("Space samples the visible composite",()=>{
  const sample=vi.fn(()=>new Uint8Array([10,20,30,255]));
  const {canvas,dispatch}=toolCanvas("sampleColor",{paintTools:{...gestures.paintTools,eyedropperSampleAll:true} as never,sampleComposite:sample});
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  expect(sample).toHaveBeenCalledOnce();
  expect(dispatch).toHaveBeenCalledWith("setBrushColor",{value:"#0a141e"});
});

for(const exit of ["escape","blur","tool"])test(`Space tap is cancelled by ${exit}`,()=>{
  const {canvas,dispatch,rerender}=toolCanvas("paintBucket");
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});
  if(exit==="escape")fireEvent.keyDown(canvas,{key:"Escape"});
  else if(exit==="blur")fireEvent.blur(canvas);
  else rerender({activeUtility:"paintBrush"});
  fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  expect(dispatch).not.toHaveBeenCalled();
});


test("holding Space does not repeat the bucket activation",async()=>{
  const {canvas,dispatch}=toolCanvas("paintBucket");
  fireEvent.keyDown(canvas,{key:" ",code:"Space"});
  for(let i=0;i<4;i++)fireEvent.keyDown(canvas,{key:" ",code:"Space",repeat:true});
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.keyUp(canvas,{key:" ",code:"Space"});
  await act(async()=>{});
  expect(sent(dispatch,"fillRegion")).toEqual([{layerId:"p",x:32.5,y:32.5}]);
});


test("fill retry fixture agrees with its independent schema",()=>{expect(new Ajv2020().validate(fillRetrySchema,fillRetry)).toBe(true)});

for(const row of fillRetry.cases)test(row.name,async()=>{
 vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
 const host=document.createElement("div");host.getBoundingClientRect=()=>new DOMRect(0,0,100,100);const first=Promise.withResolvers<unknown>(),dispatch=vi.fn().mockImplementationOnce(()=>first.promise).mockResolvedValue({kind:"applied"});
 const scene=(tolerance:number,contiguous:boolean)=><PixelEditingOverlay {...({fillTolerance:tolerance} as any)} paintTools={{...DEFAULT_PAINT_TOOLS,magicContiguous:contiguous} as any} documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:3,height:1,transform:{x:0,y:0,a:1,b:0,c:0,d:1}}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson='["p"]' activeUtility={row.utility} brushSize={1} brushOpacity={1} brushColor="#ff0000" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={()=>{}} onCameraChange={()=>{}}/>;
 const view=render(scene(row.before,row.beforeContiguous)),canvas=view.getByRole("application",{name:"Image editor"});canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
 act(()=>canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50})));await waitFor(()=>expect(dispatch.mock.calls.filter(call=>call[0]===row.action)).toHaveLength(1));
 view.rerender(scene(row.after,row.afterContiguous));await act(async()=>{first.resolve({kind:"refused",retryable:true,reason:"busy"});await first.promise;await Promise.resolve()});
 await waitFor(()=>expect(dispatch.mock.calls.filter(call=>call[0]===row.action)).toHaveLength(1+row.retries));
 const calls=dispatch.mock.calls.filter(call=>call[0]===row.action);if(row.retries)expect(calls[1]![1].press).toBe(calls[0]![1].press);else expect(view.getByRole("alert").textContent).toContain("The edit could not be applied");
});


test("paint scene schema independently requires the projected magic contiguous value",()=>{
 const validate=new Ajv().compile(sceneEditingSchema);expect(validate(sceneEditingFixture.initial)).toBe(true);expect(validate(sceneEditingFixture.edge)).toBe(true);for(const invalid of sceneEditingFixture.invalid)expect(validate(invalid)).toBe(false);
 const {magicContiguous:_,...incomplete}=sceneEditingFixture.edge.paintTools;expect(validate({...sceneEditingFixture.edge,paintTools:incomplete})).toBe(false);expect(validate({...sceneEditingFixture.edge,paintTools:{...sceneEditingFixture.edge.paintTools,magicContiguous:"false"}})).toBe(false);
});

for(const retire of [true,false])test(`frozen retouch settlement ${retire?"stops at unmount":"waits for compositing"}`,{timeout:20000},async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  const puts=recordingContexts(),side=16,raw=Buffer.from(Array.from({length:side*side},(_,i)=>[i%side*16,Math.floor(i/side)*16,90,255]).flat());
  const png=(await sharp(raw,{raw:{width:side,height:side,channels:4}}).png().toBuffer()).toString("base64");
  expect(await sharp(Buffer.from(png,"base64")).ensureAlpha().raw().toBuffer()).toEqual(raw);
  const layers=[{kind:"pixel",id:"p",width:side,height:side,imageKey:"a"}],documentJson=JSON.stringify({layers});
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:16,height:16} as DOMRect);
  const dispatch=vi.fn(),composited=vi.fn(()=>false),previews=vi.fn();
  const props={documentJson,assetsJson:JSON.stringify({a:{mime:"image/png",data:png}}),assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility:"retouchSmudge",brushSize:4,brushOpacity:1,brushColor:"#000000",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onPreview:previews,composited,onWheel:()=>{},onCameraChange:()=>{}};
  const view=render(<PixelEditingOverlay {...props}/>),surface=view.getByRole("application",{name:"Image editor"});
  surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const pointer=(type:string,x:number)=>act(()=>{surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX:x,clientY:8}));});
  pointer("pointerdown",2);await waitForWithin(()=>expect(puts.get(view.container.querySelector<HTMLCanvasElement>("[data-live-stroke]")!)?.length).toBeGreaterThan(0),3000);
  pointer("pointermove",10);pointer("pointerup",10);await waitForWithin(()=>expect(dispatch.mock.calls.some(call=>call[0]==="retouchStroke")).toBe(true),3000);
  const args=dispatch.mock.calls.find(call=>call[0]==="retouchStroke")![1] as {press:string};
  pointer("pointerdown",3);expect(view.container.querySelectorAll("[data-held-press]").length).toBeGreaterThan(0);
  let next=0;const frames=new Map<number,FrameRequestCallback>();
  vi.stubGlobal("requestAnimationFrame",(fn:FrameRequestCallback)=>{frames.set(++next,fn);return next;});
  vi.stubGlobal("cancelAnimationFrame",(id:number)=>frames.delete(id));
  view.rerender(<PixelEditingOverlay {...props} documentJson={JSON.stringify({layers,presses:{p:{refused:[args.press]}}})}/>);
  expect(frames.size).toBeGreaterThan(0);
  if(retire){view.unmount();expect(frames.size).toBe(0);}
  else{composited.mockReturnValue(true);act(()=>{const batch=[...frames.values()];frames.clear();for(const frame of batch)frame(0);});expect(view.container.querySelectorAll("[data-held-press]")).toHaveLength(0);view.unmount();}
});

import { describe, expect, it } from "vitest";
import { createShownWorld3dV1, dispatchCurrentViewV1, dispatchCurrentViewControlV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts";

describe("scoped renderer action handoff", () => {
 it("binds the addressed destination and refuses stale, ambiguous, or foreign rendered views", () => {
  const shell=document.createElement("div"), element=document.createElement("div"), previewElement=document.createElement("div");
  shell.dataset.shellId="original";
  shell.append(element,previewElement); document.body.append(shell);
  const preview={documentId:"doc",controllerId:"controller",surfaceId:"preview-surface",windowId:"preview",subject:"subject"};
  const destination={shell,element,documentId:"doc",controllerId:"controller",surfaceId:"panel",windowId:"editor",subject:"subject",photoId:"photo",action:"applyView"};
  const registry=createShownWorld3dV1(); let x=0;
  const row=()=>({ ...preview, element:previewElement, drawn: true, pictureReady: true, scene:{} as never, camera:{} as never, capture:()=>({subject:"subject",position:[x,0,1],target:[0,0,0],up:[0,1,0],verticalFieldOfView:1}),adopt:()=>{} });
  const retire=registry.show(row); const sent: unknown[]=[]; const send=(v:unknown)=>sent.push(v);
  expect(dispatchCurrentViewV1(registry,preview,destination,()=>destination,send)).toBe(true);
  expect(sent).toHaveLength(1); expect(sent[0]).toMatchObject({destination:{photoId:"photo",windowId:"editor"},view:{windowId:"preview",subject:"subject",position:[0,0,1]}});
  expect(dispatchCurrentViewV1(registry,{...preview,subject:"other"},destination,()=>destination,send)).toBe(false);
  const duplicate=registry.show(() => row()); expect(dispatchCurrentViewV1(registry,preview,destination,()=>destination,send)).toBe(false); duplicate();
  const blank=registry.show(() => ({...row(),capture:()=>null})); expect(dispatchCurrentViewV1(registry,preview,destination,()=>destination,send)).toBe(false); blank();
  let reads=0; expect(dispatchCurrentViewV1(registry,preview,destination,()=>++reads===1?destination:{...destination,photoId:"other"},send)).toBe(false);
  reads=0; expect(dispatchCurrentViewV1(registry,preview,destination,()=>{if(++reads===2)x=2;return destination;},send)).toBe(false);
  x=0; const foreign=document.createElement("div"); document.body.append(foreign); foreign.append(previewElement);
  expect(dispatchCurrentViewV1(registry,preview,destination,()=>destination,send)).toBe(false);
  shell.append(previewElement);
  const request = {documentId:"doc",controllerId:"controller",previewSurfaceId:"preview-surface",previewWindowId:"preview",subject:"subject",destinationSurfaceId:"panel",destinationWindowId:"editor",photoId:"photo",action:"applyView"};
  const record={id:"button"}, owner={}, port={identity:owner, read:()=>record, disabled:()=>false};
  expect(dispatchCurrentViewControlV1(registry,port,record,request,destination,()=>destination,send)).toBe(true);
  expect(dispatchCurrentViewControlV1(registry,{...port,read:()=>({...record})},record,request,destination,()=>destination,send)).toBe(false);
  expect(dispatchCurrentViewControlV1(registry,port,record,{...request,photoId:"other"},destination,()=>destination,send)).toBe(false);
  expect(dispatchCurrentViewControlV1(registry,{...port,disabled:()=>true},record,request,destination,()=>destination,send)).toBe(false);
  let controlReads = 0; const rerendered = {...port,read:()=>++controlReads === 1 ? record : {...record}};
  expect(dispatchCurrentViewControlV1(registry,rerendered,record,request,destination,()=>destination,send)).toBe(false);
  expect(sent).toHaveLength(2);
  retire(); expect(dispatchCurrentViewV1(registry,preview,destination,()=>destination,send)).toBe(false);
  expect(sent).toHaveLength(2); shell.remove(); foreign.remove();
 });
});

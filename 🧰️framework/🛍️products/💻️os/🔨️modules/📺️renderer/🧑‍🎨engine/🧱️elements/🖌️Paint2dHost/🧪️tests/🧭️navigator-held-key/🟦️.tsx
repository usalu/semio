// @vitest-environment jsdom
/** 🧭️ The Navigator pointer gesture retains its linked composite through release. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { uiI18n } from "@semio-tech/ui-react";
import { Matrix3, Vector3 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dHost } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🧭️navigator-camera/🔣️.json";
const createRasterSession = vi.hoisted(() => vi.fn(() => new Promise(() => {})));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async load => ({ ...await load<Record<string, unknown>>(), createRasterSession }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

for (const key of ["Enter", "ArrowRight"]) it(`keeps the original link and view when ${key} is pressed during a held drag`, async () => {
  await uiI18n.changeLanguage("en");
  const sample = fixture.cases[0]!, actions: any[] = [];
  const scene = { documentSyncJson: JSON.stringify({ schema:"raster.document", layers:[] }), assetsJson:"{}", cameraJson:JSON.stringify(sample.camera), selectionJson:"[]", activeUtility:"brush", brushSize:12, brushOpacity:1, brushColor:"#000000", brushHardness:1, paintTarget:"pixels" as const, maskValue:255, fillTolerance:24, editingOptions:{ filterKind:"brightness" as const, filterAmount:0, imageGrid:{x:0,y:0,width:512,height:512,bilinear:true} }, viewMode:"navigator" as const, compositeCameraJson:JSON.stringify({x:8,y:9,zoom:3}), compositeWindowId:fixture.linkedCompositeId, ...(sample.viewport ? { compositeViewportJson:JSON.stringify(sample.viewport) } : {}) };
  const node = (link:string) => ({ type:"componentScene" as const, surfaceId:"navigator-camera", controllerId:"raster", componentKind:"paint2d" as const, paint2d:{ ...scene, compositeWindowId:link } });
  const action = (value:unknown) => { actions.push(value); };
  const view = render(<Paint2dHost node={node(fixture.linkedCompositeId)} onAction={action} />);
  const host = view.container.querySelector<HTMLElement>("[data-surface-id=navigator-camera]")!;
  const [x,y,width,height] = sample.surface;
  vi.spyOn(host,"getBoundingClientRect").mockReturnValue(new DOMRect(x,y,width,height));
  const input = view.getByRole("application", { name:"Raster navigator" });
  input.setPointerCapture = () => {}; input.hasPointerCapture = () => false;
  await act(async () => { input.dispatchEvent(new PointerEvent("pointerdown", { bubbles:true, pointerId:1, button:0, clientX:sample.point[0], clientY:sample.point[1] })); });
  view.rerender(<Paint2dHost node={node(fixture.relinkedCompositeId)} onAction={action} />);
  expect(fireEvent.keyDown(input, { key })).toBe(false);
  expect(actions).toHaveLength(0);
  await act(async () => { input.dispatchEvent(new PointerEvent("pointerup", { bubbles:true, pointerId:1, button:0, clientX:sample.point[0], clientY:sample.point[1] })); });
  const matrix = new Matrix3().set(sample.camera.zoom,0,width/2-sample.camera.x*sample.camera.zoom,0,sample.camera.zoom,height/2-sample.camera.y*sample.camera.zoom,0,0,1).invert();
  const point = new Vector3(sample.point[0]-x,sample.point[1]-y,1).applyMatrix3(matrix);
  expect([point.x,point.y]).toEqual([sample.recenter.x,sample.recenter.y]);
  expect(actions).toHaveLength(1);
  expect(actions[0]).toMatchObject({ action:"recenterComposite", args:{ targetWindowId:fixture.linkedCompositeId, ...sample.recenter } });
  expect(fireEvent.keyDown(input, { key:"Enter", isComposing:true })).toBe(true);
  expect(actions).toHaveLength(1);
  fireEvent.keyDown(input, { key:"Enter" });
  expect(actions[1]).toMatchObject({ action:"recenterComposite", args:{ targetWindowId:fixture.relinkedCompositeId } });
});

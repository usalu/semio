import { expect, test } from "vitest";
import Ajv from "ajv";
import { createShownWorld3dV1, captureShownWorld3dV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts";
import fixture from "./🧫️shown-capture.json";

test("captures only the same ready document window and retires stale results", async () => {
 expect(new Ajv().validate({ type:"object", required:["document","window","png"], properties:{ document:{type:"string"}, window:{type:"string"}, png:{type:"array",items:{type:"integer",minimum:0,maximum:255}} }, additionalProperties:false }, fixture)).toBe(true);
 const source = createShownWorld3dV1(); let ready = true, finish!: (value: Blob) => void;
 const scene = {} as never, element = {} as never, capture = () => new Promise<Blob>(resolve => { finish = resolve; });
 let currentCapture: (() => Promise<Blob>) | null = capture, controller = "owner";
 const show = source.show(() => ({ documentId:fixture.document, windowId:fixture.window, surfaceId:"surface",controllerId:controller,scene,camera:{} as never,element,drawn:ready,capture:currentCapture }));
 const start = () => captureShownWorld3dV1(source, fixture.document, fixture.window, new AbortController().signal);
 expect(await captureShownWorld3dV1(source,"other",fixture.window,new AbortController().signal)).toBeNull();
 ready = false; expect(await start()).toBeNull(); ready = true;
 const duplicate = source.show(() => ({ documentId:fixture.document, windowId:fixture.window, surfaceId:"surface",controllerId:"owner",scene,camera:{} as never,element,drawn:true,capture }));
 expect(await start()).toBeNull(); duplicate();
 const accepted = start(); finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect((await accepted)?.size).toBe(fixture.png.length);
 const stale = start(); source.touch(); finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect(await stale).toBeNull();
 const ownerChanged = start(); controller = "other"; finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect(await ownerChanged).toBeNull(); controller = "owner";
 const replaced = start(); currentCapture = null; finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect(await replaced).toBeNull(); currentCapture = capture;
 const abort = new AbortController(), cancelled = captureShownWorld3dV1(source,fixture.document,fixture.window,abort.signal); abort.abort(); finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect(await cancelled).toBeNull();
 const retired = start(); show(); finish(new Blob([new Uint8Array(fixture.png)],{type:"image/png"})); expect(await retired).toBeNull();
});

/** 🔤️ A text edit record opens the entry field on the drawing with the text selected, speaks the entry actions, stays on its text while the camera moves and goes with the record. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { rememberCanvas2dLayerChunks } from "@semio-tech/framework";
import { OrthographicCamera, Vector3 } from "three";
import { afterEach, beforeAll, expect, it } from "vitest";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { canvasCursorZonesV1 } from "../../🖱️cursors/🟦️.ts";
import { CanvasTextEditV1Field, canvasTextEditV1 } from "../../🔤️text-edit/🟦️.tsx";
import fixture from "../🧫️fixtures/🔤️text-edit.json";

afterEach(cleanup);
beforeAll(() => {
  Object.defineProperty(HTMLTextAreaElement.prototype, "offsetWidth", { configurable: true, get: () => fixture.field.width });
  Object.defineProperty(HTMLTextAreaElement.prototype, "offsetHeight", { configurable: true, get: () => fixture.field.height });
});

const layers = (multiline: boolean) => JSON.stringify([{ role: "meta", utility: "select" }, { id: "meta:text-edit", role: "meta", textEntry: { x: 10, y: 20, text: "Office", multiline, name: "Room name" } }]);
const surface = document.createElement("div");
surface.tabIndex = 0;
surface.getBoundingClientRect = () => new DOMRect(0, 0, 400, 300);
const camera = observedCameraRefV1(fixture.opened);

it("is absent without a record", () => {
  expect(canvasTextEditV1(JSON.stringify([{ role: "meta" }]))).toBeNull();
});

it("finds the text and the cursors of a picture that arrived in chunks", () => {
  const picture = "canvas2d:picture:text-edit-law", zone = { x: 1, y: 2, radius: 3, cursor: "ew-resize" };
  rememberCanvas2dLayerChunks(picture, [JSON.stringify([{ role: "meta", cursors: [zone] }]), JSON.stringify([{ role: "meta", textEntry: { x: 10, y: 20, text: "Office", multiline: false, name: "Room name" } }])]);
  expect([canvasTextEditV1(picture)?.text, canvasCursorZonesV1(picture)]).toEqual(["Office", [zone]]);
});

for (const multiline of [false, true])
  it(`edits a ${multiline ? "multiline" : "single-line"} text in place`, () => {
    document.body.append(surface);
    const sent: unknown[] = [];
    const edit = canvasTextEditV1(layers(multiline))!;
    const view = render(<CanvasTextEditV1Field edit={edit} camera={camera} surface={{ current: surface }} onAction={(action, args) => sent.push([action, args?.value])} />);
    const field = view.container.querySelector("textarea")!;
    expect([document.activeElement === field, field.value.slice(field.selectionStart, field.selectionEnd), field.getAttribute("aria-label"), field.style.transform]).toEqual([true, "Office", "Room name", "translate(220px, 190px) translate(-50%, -50%) scale(1)"]);
    fireEvent.change(field, { target: { value: "Lab" } });
    const shiftEnter = fireEvent.keyDown(field, { key: "Enter", shiftKey: true });
    expect(shiftEnter).toBe(multiline);
    fireEvent.keyDown(field, { key: "Enter" });
    fireEvent.keyDown(field, { key: "Escape" });
    expect(sent).toEqual([["engagementInput", "Lab"], ...(multiline ? [] : [["engagementSubmit", "Lab"]]), ["engagementSubmit", "Lab"], ["canvasEscape", undefined]]);
    view.unmount();
    expect(document.activeElement === surface).toBe(true);
    surface.remove();
  });

function open() {
  const sent: unknown[] = [];
  const edit = { ...canvasTextEditV1(layers(true))!, ...fixture.anchor };
  const drawing = (field: boolean, host: HTMLElement | null) => (
    <div tabIndex={0}>
      <canvas />
      {field && <CanvasTextEditV1Field edit={edit} camera={camera} surface={{ current: host }} onAction={(action) => sent.push(action)} />}
    </div>
  );
  camera.current = fixture.opened;
  const view = render(drawing(false, null));
  const host = view.container.querySelector("div")!;
  host.getBoundingClientRect = () => new DOMRect(0, 0, fixture.view.width, fixture.view.height);
  view.rerender(drawing(true, host));
  return { canvas: host.querySelector("canvas")!, sent, field: host.querySelector("textarea")!, close: () => view.unmount() };
}

it("stays on its text through pan and zoom without a render, keeping focus, selection and an open composition", () => {
  const { field, sent, close } = open();
  field.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
  field.setSelectionRange(1, 4);
  const oracle = new OrthographicCamera(-200, 200, 150, -150, 0.1, 10);
  oracle.position.z = 1;
  for (const row of fixture.rows) {
    const started = performance.now();
    camera.current = row.camera;
    expect(performance.now() - started, row.id).toBeLessThan(16);
    const match = /translate\((-?[\d.]+)px, (-?[\d.]+)px\).*scale\(([\d.]+)\)/u.exec(field.style.transform)!;
    expect([Number(match[1]), Number(match[2])], row.id).toEqual(row.centre.map((value) => expect.closeTo(value, 6)));
    expect(Number(match[3]), row.id).toBeCloseTo(row.scale, 10);
    expect(field.style.opacity, row.id).toBe(row.visible ? "1" : "0");
    oracle.zoom = row.camera.zoom;
    oracle.position.set(row.camera.x, row.camera.y, 1);
    oracle.updateProjectionMatrix();
    oracle.updateMatrixWorld();
    const projected = new Vector3(fixture.anchor.x, fixture.anchor.y, 0).project(oracle);
    const screen = [(projected.x + 1) * 200, (projected.y + 1) * 150];
    const half = [fixture.field.width * row.scale / 2, fixture.field.height * row.scale / 2];
    expect([Number(match[1]), Number(match[2])], `${row.id} (three)`).toEqual(screen.map((value, axis) => expect.closeTo(Math.min([400, 300][axis]! - half[axis]!, Math.max(half[axis]!, value)), 6)));
    expect([document.activeElement === field, field.selectionStart, field.selectionEnd, field.value], row.id).toEqual([true, 1, 4, "Office"]);
  }
  expect(sent).toEqual([]);
  close();
});

it("passes wheel and the middle button on to the drawing and keeps the focus", () => {
  const { canvas, field, sent, close } = open();
  const heard: unknown[] = [];
  canvas.addEventListener("wheel", (event) => heard.push(["wheel", event.deltaY, event.ctrlKey, event.clientX]));
  canvas.addEventListener("pointerdown", (event) => heard.push(["pointerdown", event.button]));
  expect(field.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, deltaY: -100, ctrlKey: true, clientX: 7 }))).toBe(false);
  expect(field.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, cancelable: true, button: 1 }))).toBe(false);
  field.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, cancelable: true, button: 0 }));
  expect(canvas.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 1 }))).toBe(false);
  expect(canvas.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0 }))).toBe(true);
  expect(heard).toEqual([["wheel", -100, true, 7], ["pointerdown", 1]]);
  expect(sent).toEqual([]);
  close();
});

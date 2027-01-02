import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/📝️text/physical-text-press.json";
import { Canvas2dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

it.each(fixture.cases)("$name", async row => {
  const {width,height} = fixture.viewport;
  const capture = new Set<number>();
  const rect = {x:0,y:0,left:0,top:0,right:width,bottom:height,width,height,toJSON:() => ({})};
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue(rect);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const onAction = vi.fn();
  const view = render(createElement(Canvas2dHost, {
    node: {
      type:"componentScene", surfaceId:"text-touch", controllerId:"draw-test", componentKind:"canvas-2d",
      canvas2d:{cameraX:0,cameraY:0,zoom:1,layersJson:JSON.stringify([
        {role:"meta",utility:row.release?"text":"select",textAhead:row.release,textBoxes:[[-1000,-1000,1000,1000]]},
      ])},
    },
    onAction,
  } as never));
  const canvas = view.container.querySelector("canvas")!;
  canvas.setPointerCapture = id => {capture.add(id);};
  canvas.hasPointerCapture = id => capture.has(id);
  canvas.releasePointerCapture = id => {capture.delete(id);};
  await act(async () => {});
  expect(canvas.width).toBe(width);
  await act(async () => {
    const surface = view.container.querySelector<HTMLElement>(".semio-canvas-2d-host")!;
    const isSpacePan = row.events.some(([type]) => type === "keydown");
    if (isSpacePan) surface.focus();
    for (const [type,id,time,x,y] of row.events) {
      if (type === "keydown" || type === "keyup") {
        surface.dispatchEvent(new KeyboardEvent(type,{bubbles:true,key:fixture.panKey}));
        continue;
      }
      const event = Object.assign(new Event(type as string, {bubbles:true}), {
        pointerId:id, pointerType:isSpacePan ? "mouse" : "touch", clientX:x, clientY:y, button:0, buttons:type === "pointerdown" || type === "pointermove" ? 1 : 0,
        isPrimary:id === 1,
      });
      Object.defineProperty(event,"timeStamp",{value:time});
      canvas.dispatchEvent(event);
    }
  });
  using sql = new DatabaseSync(":memory:");
  const {result} = sql.prepare(`
    with events as (
      select value ->> 0 as kind,value ->> 1 as id,value ->> 2 as at from json_each(?)
    ), contacts as (
      select d.id,d.at as began,(select min(e.at) from events e where e.id=d.id and e.at>d.at and e.kind in ('pointerup','pointercancel')) as ended
      from events d where d.kind='pointerdown'
      and not exists (
        select 1 from events k where k.kind='keydown' and k.at<d.at
        and not exists(select 1 from events u where u.kind='keyup' and u.at between k.at and d.at)
      )
    ), releases as (
      select c.* from contacts c
      where exists(select 1 from events e where e.id=c.id and e.at=c.ended and e.kind='pointerup')
      and not exists(select 1 from contacts o where o.id<>c.id and o.began<c.ended and o.ended>c.began)
    )
    select case when ? and count(*)>0 then 'release' when not ? and count(*)=2 then 'double' end as result from releases
  `).get(JSON.stringify(row.events),Number(row.release),Number(row.release)) as {result: string | null};
  expect(result).toBe(row.expected);
  const draft = view.container.querySelector("[data-text-ahead]");
  expect(draft === document.activeElement).toBe(row.expected !== null);
  if (row.expected === "release") expect(onAction.mock.calls.some(([action]) => action.action === "canvasPointerUp")).toBe(true);
  if (row.expected === "double") expect(onAction.mock.calls.some(([action]) => action.action === "canvasDoubleClick")).toBe(true);
});

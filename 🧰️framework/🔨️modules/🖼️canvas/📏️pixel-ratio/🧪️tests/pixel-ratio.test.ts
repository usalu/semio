/** 🖥️ Canvas scale changes rearm their media query and stop at disposal. */
import { expect, test } from "vitest";
import fixture from "./🔣️.json";
import { watchCanvasPixelRatio } from "../🟦️.ts";

test("a canvas in a document without a view owns no display observer", () => {
  const detached = document.implementation.createHTMLDocument();
  const reported: number[] = [];
  const dispose = watchCanvasPixelRatio(detached.defaultView, () => reported.push(1));
  dispose();
  expect(reported).toEqual(fixture.detachedReports);
});

test("tracks display scale changes once and removes the current listeners on dispose", () => {
  const reported: number[] = [];
  const queries: string[] = [];
  const queriesEvents: EventTarget[] = [];
  const view = Object.assign(new EventTarget(), {
    devicePixelRatio: fixture.initial,
    matchMedia(query: string) {
      queries.push(query);
      const eventTarget = new EventTarget();
      queriesEvents.push(eventTarget);
      return eventTarget;
    },
  });
  const dispose = watchCanvasPixelRatio(view as unknown as Window, () => reported.push(view.devicePixelRatio));
  for (const step of fixture.events) {
    view.devicePixelRatio = step.ratio;
    (step.type === "change" ? queriesEvents.at(-1)! : view).dispatchEvent(new Event(step.type));
  }
  expect(reported).toEqual(fixture.reported);
  expect(queries).toEqual([fixture.initial, ...fixture.reported].map(ratio => `(resolution: ${ratio}dppx)`));
  dispose();
  view.devicePixelRatio = 3;
  queriesEvents.at(-1)!.dispatchEvent(new Event("change"));
  view.dispatchEvent(new Event("resize"));
  expect(reported).toEqual(fixture.reported);
});

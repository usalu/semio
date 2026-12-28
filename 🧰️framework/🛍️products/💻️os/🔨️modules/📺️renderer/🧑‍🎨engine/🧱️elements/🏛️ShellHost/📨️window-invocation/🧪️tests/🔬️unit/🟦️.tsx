import { afterEach, expect, it } from "vitest";
import { createElement } from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import isEqual from "lodash/isEqual";
import { releaseWindowPointersV1, windowHostEventHandlersV1 } from "../../🟦️.ts";
import cases from "./held-inputs.json";

afterEach(cleanup);

it.each(cases)("isolates $name", ({ steps, expected }) => {
  const events: string[] = [];
  const pane = (shell: string, key: number) => createElement("div", {
    key, tabIndex: 0, "data-window-focus-boundary": "",
    ...windowHostEventHandlersV1("editor", "sheet", action => {
      events.push(shell + ":" + (action.args as { kind: string }).kind);
    }, () => false),
  });
  const shells = new Map(["A", "B"].map(name => [name, render(pane(name, 0))]));
  for (const step of steps) {
    const [name, verb] = step.split(":") as [string, string];
    const shell = shells.get(name)!;
    const target = shell.container.firstElementChild!;
    switch (verb) {
      case "render": shell.rerender(pane(name, 0)); break;
      case "replace": shell.rerender(pane(name, 1)); break;
      case "recover": releaseWindowPointersV1(shell.container); break;
      case "down": fireEvent.keyDown(target, { key: "a" }); break;
      case "up": fireEvent.keyUp(target, { key: "a" }); break;
      case "blur": fireEvent.blur(target); break;
      case "press":
      case "release":
      case "loss": {
        const type = { press: "pointerdown", release: "pointerup", loss: "lostpointercapture" }[verb];
        fireEvent(target, Object.assign(new Event(type, { bubbles: true }), { pointerId: 7 }));
        break;
      }
      default: throw new Error(step);
    }
  }
  expect(isEqual(events, expected), JSON.stringify(events)).toBe(true);
});

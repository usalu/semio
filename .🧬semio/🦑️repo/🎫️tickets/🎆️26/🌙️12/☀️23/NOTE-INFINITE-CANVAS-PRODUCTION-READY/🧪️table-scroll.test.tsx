import { act, createElement } from "react";
import { afterEach, describe, expect, it } from "vitest";
import Ajv from "ajv";
import { computeAccessibleName, getRole } from "dom-accessibility-api";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { InkCanvasHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { useInkTestViewport } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-test-viewport/🟦️.ts";
import { collaborationEn, collaborationDe } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts";
import fixture from "./🧫️table-scroll.json";
import schema from "./🧫️table-scroll.schema.json";

afterEach(cleanup);
describe("read-only table preview", () => {
  useInkTestViewport(fixture.viewport);
  it("keeps native scroll reachable and editable fit available", () => {
    expect(new Ajv().validate(schema, fixture)).toBe(true);
    for (const row of fixture.cases) {
      const actions: any[] = [];
      const block = { ...fixture.table, locked: row.locked };
      const document = { schema: "ink.document", id: "preview", camera: { x: 0, y: 0, zoom: 1 }, blocks: [block] };
      const node = { type: "componentScene", surfaceId: "surface", controllerId: "controller", componentKind: "ink-canvas", inkCanvas: { documentJson: JSON.stringify(document), selectionJson: "[]", activeUtility: "selectDirect", viewMode: "composite", interactive: row.interactive, interactionDomain: { id: "domain", granularityId: "item" } } };
      const mounted = render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any));
      const root = mounted.container.querySelector('[data-surface-id="surface"]')!;
      const region = root.querySelector('[data-ink-table-scroll]') as HTMLElement | null;
      if (row.scroll) {
        expect(region, row.id).not.toBeNull();
        expect(getRole(region!)).toBe("region");
        expect(computeAccessibleName(region!)).toBe(`${fixture.labels.en}: ${block.name}`);
        expect(region!.tabIndex).toBe(0);
        expect(region!.style.overflow).toBe("auto");
        expect(region!.style.touchAction).toBe("pan-x pan-y");
        expect(region!.textContent).toContain("Row 18");
        expect(root.querySelector('[data-ink-fit-table]')).toBeNull();
        region!.focus();
        expect(documentActive()).toBe(region);
        Object.defineProperties(region!, { scrollHeight: { configurable: true, value: 400 }, clientHeight: { configurable: true, value: 100 } });
        for (const gesture of fixture.keyboard) {
          region!.scrollTop = gesture.top;
          const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...gesture });
          act(() => { region!.dispatchEvent(event); });
          expect(region!.scrollTop, gesture.key).toBe(gesture.expected);
          expect(event.defaultPrevented, gesture.key).toBe(gesture.prevented);
        }

        region!.scrollTop = 100;
        const childKey = new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true, cancelable: true });
        act(() => { region!.querySelector("td")!.dispatchEvent(childKey); });
        expect(region!.scrollTop).toBe(100);
        expect(childKey.defaultPrevented).toBe(false);
        const handledKey = new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true, cancelable: true });
        handledKey.preventDefault();
        act(() => { region!.dispatchEvent(handledKey); });
        expect(region!.scrollTop).toBe(100);
        expect(fireEvent.keyDown(region!, { key: "Tab" })).toBe(true);
        const wheel = new WheelEvent("wheel", { deltaY: 40, bubbles: true, cancelable: true });
        act(() => { region!.dispatchEvent(wheel); });
        expect(wheel.defaultPrevented).toBe(false);
        for (const element of region!.querySelectorAll("table, thead, tbody, tr, th, td")) expect((element as HTMLElement).style.touchAction).toBe("auto");
        expect(fireEvent.pointerDown(region!, { pointerId: 7, button: 0 })).toBe(true);
        expect(actions.filter(a => a.action === "inkApplyEvents" || a.action === "setCamera")).toEqual([]);
      } else {
        expect(region).toBeNull();
        expect(root.querySelector('[data-ink-fit-table]')).not.toBeNull();
      }
      cleanup();
    }
    expect(collaborationEn.ink.scrollTable.label.normal).toBe(fixture.labels.en);
    expect(collaborationDe.ink.scrollTable.label.normal).toBe(fixture.labels.de);
  });
});
function documentActive() { return globalThis.document.activeElement; }

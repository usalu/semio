import React from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { fireEvent, waitFor } from "@testing-library/react";
import { TableHost, tableHoverActionArgs } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🐁️row-hover/🔣️.json" with { type: "json" };

afterEach(cleanup);

const mount = (onAction: (action: unknown) => unknown, domain = true) => render(
  <TableHost
    node={{
      type: "componentScene",
      surfaceId: fixture.surfaceId,
      controllerId: fixture.controllerId,
      componentKind: "table",
      table: { columnsJson: JSON.stringify(fixture.columns), rowsJson: JSON.stringify(fixture.rows), ...(domain ? { domainId: fixture.domainId, domainGranularityId: fixture.granularityId } : {}) },
    }}
    onAction={onAction as never}
  />,
);
const hovers = (onAction: ReturnType<typeof vi.fn>) => onAction.mock.calls.map(([action]) => action).filter((action) => action.action === "interactionHover").map((action) => ({ domainId: action.args.domainId, channel: action.args.channel, targets: JSON.parse(action.args.targets) }));
const enter = (element: Element) => fireEvent.mouseOver(element, { relatedTarget: document.body });
const leave = (element: Element) => fireEvent.mouseOut(element, { relatedTarget: document.body });
const row = (view: ReturnType<typeof mount>, id: string) => view.container.querySelector(`tbody tr[data-row-id="${id}"]`)!;

describe("table row hover on a domain-bound table", () => {
  it("builds the neutral wire shape", () => {
    expect(tableHoverActionArgs(fixture.domainId, fixture.granularityId, "beam-kvh-c24")).toEqual({ ...fixture.expected.enterFirst, targets: JSON.stringify(fixture.expected.enterFirst.targets) });
    expect(JSON.parse(tableHoverActionArgs(fixture.domainId, fixture.granularityId, null).targets)).toEqual([]);
  });

  it("publishes the hovered row on the pointer channel, follows the pointer and clears when it leaves", async () => {
    const onAction = vi.fn(async (_action: unknown) => undefined);
    const view = mount(onAction);
    enter(row(view, "beam-kvh-c24"));
    await waitFor(() => expect(hovers(onAction)).toEqual([fixture.expected.enterFirst]));
    leave(row(view, "beam-kvh-c24"));
    enter(row(view, "beam-steel-ipe200"));
    await waitFor(() => expect(hovers(onAction).at(-1)).toEqual(fixture.expected.enterSecond));
    leave(row(view, "beam-steel-ipe200"));
    await waitFor(() => expect(hovers(onAction).at(-1)).toEqual(fixture.expected.leave));
    expect(onAction.mock.calls.every(([action]) => {
      const windowId = (action as { args: { windowId: unknown } }).args.windowId;
      return windowId === "sourcing.pool.table" || windowId === fixture.windowId;
    })).toBe(true);
  });

  it("publishes nothing for a table without a domain", async () => {
    const onAction = vi.fn(async () => undefined);
    const view = mount(onAction, false);
    enter(row(view, "beam-kvh-c24"));
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(hovers(onAction)).toEqual([]);
  });
});

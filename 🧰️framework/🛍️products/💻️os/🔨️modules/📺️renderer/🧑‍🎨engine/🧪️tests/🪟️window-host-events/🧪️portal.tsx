import * as React from "react";
import { fireEvent, render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ContextMenuController, uiDataLabel } from "@semio-tech/ui-react";
import { windowHostEventHandlersV1 } from "../../🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts";

describe("pane context menu focus", () => {
  it("keeps the portal in its invoking pane and reports a real exit", () => {
    const events: unknown[] = [];
    const pointers: string[] = [];
    const captures: string[] = [];
    let gestureOpen = false;
    const capture = (event: PointerEvent) => captures.push(event.type);
    window.addEventListener("pointerdown", capture, true);
    function Fixture() {
      const host = React.useRef<HTMLDivElement>(null);
      const [open, setOpen] = React.useState(false);
      return <div onPointerDown={() => pointers.push("down")} onPointerMove={() => pointers.push("move")} onPointerUp={() => pointers.push("up")} data-window-focus-owner="same-id" data-window-focus-boundary="" data-window-content-layout="scene" {...windowHostEventHandlersV1("editor", "same-id", action => events.push(action.args), () => gestureOpen)}>
        <div data-window-content-layout="nested"><div ref={host}><button onClick={() => setOpen(true)}>Open</button>
          <ContextMenuController focusOwnerRef={host} open={open} position={{ x: 10, y: 10 }} items={[{ id: "action", label: uiDataLabel("Action") }]} title={uiDataLabel("Menu")} onOpenChange={setOpen} />
        </div></div>
      </div>;
    }
    const { getByText } = render(<Fixture />);
    const opener = getByText("Open") as HTMLButtonElement;
    opener.focus();
    gestureOpen = true;
    fireEvent.click(opener);
    expect(document.activeElement?.getAttribute("role")).toBe("menu");
    expect(document.activeElement?.closest("[data-window-focus-portal-owner]")?.getAttribute("data-window-focus-portal-owner")).toBe("same-id");
    expect(events).toEqual([]);
    const row = getByText("Action");
    fireEvent.pointerDown(row);
    fireEvent.pointerMove(row);
    fireEvent.pointerUp(row);
    expect(pointers).toEqual([]);
    expect(captures).toEqual(["pointerdown"]);
    window.removeEventListener("pointerdown", capture, true);
    const outside = document.createElement("button");
    document.body.append(outside);
    outside.focus();
    expect(events).toEqual([{ windowId: "same-id", kind: "blur" }]);
    outside.remove();
  });
});

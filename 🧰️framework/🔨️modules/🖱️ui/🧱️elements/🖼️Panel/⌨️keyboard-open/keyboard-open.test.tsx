import * as React from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { notePanelKeyboardOpenV1, usePanelKeyboardOpenV1 } from "./🟦️.ts";

afterEach(cleanup);

function Fixture() {
  const [visible, setVisible] = React.useState(false);
  const panel = React.useRef<HTMLDivElement>(null);
  const body = React.useRef<HTMLDivElement>(null);
  usePanelKeyboardOpenV1({ root: document, anchor: "left" as never, visible, tabId: "one", panel, body, onClose: () => setVisible(false) });
  return visible ? <div ref={panel} data-slot="panel" data-anchor="left"><button data-tab-id="one">Open tab</button><div ref={body}><button>Panel action</button></div></div> : <div data-slot="panel-chrome-tab-bar" data-anchor="left" onClickCapture={event => notePanelKeyboardOpenV1(event, document, "left" as never)}><button data-tab-id="one" onClick={() => setVisible(true)}>Open tab</button></div>;
}

describe("panel keyboard focus", () => {
  it("moves keyboard activation into the panel and returns focus on Escape", () => {
    render(<Fixture />);
    const trigger = screen.getByRole("button", { name: "Open tab" });
    trigger.focus();
    fireEvent.click(trigger, { detail: 0 });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Panel action" }));
    fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Open tab" }));
  });
  it("does not move focus for pointer activation", () => {
    render(<Fixture />);
    fireEvent.click(screen.getByRole("button", { name: "Open tab" }), { detail: 1 });
    expect(document.activeElement).not.toBe(screen.getByRole("button", { name: "Panel action" }));
  });
});

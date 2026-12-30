/** ⌨️ Keyboard panel activation transfers and restores focus. */
import React from "react";
import { fireEvent, render, cleanup } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import rows from "./keyboard-open.json";
import { notePanelKeyboardOpenV1, usePanelKeyboardOpenV1 } from "../⌨️keyboard-open/🟦️.ts";

afterEach(cleanup);
function Fixture() {
  const [visible, setVisible] = React.useState(false);
  const root = React.useRef<HTMLDivElement>(null), panel = React.useRef<HTMLDivElement>(null), body = React.useRef<HTMLDivElement>(null);
  usePanelKeyboardOpenV1({ root: root.current ?? undefined, anchor: "top-right", visible, tabId: "one", body, onClose: () => setVisible(false) });
  return <div ref={root}><button data-tab-id="one" onClick={event => { notePanelKeyboardOpenV1(event, root.current!, "top-right"); setVisible(true); }}>Open</button>{visible && <div ref={panel}><div ref={body}><button>Content</button></div></div>}</div>;
}
it.each(rows)("handles $name", ({ detail, focusBody }) => {
  const view = render(<Fixture />);
  const trigger = view.getByText("Open"); trigger.focus();
  fireEvent.click(trigger, { detail });
  const content = view.getByText("Content");
  expect(document.activeElement === content).toBe(focusBody);
  if (focusBody) { fireEvent.keyDown(content, { key: "Escape" }); expect(document.activeElement).toBe(trigger); expect(view.queryByText("Content")).toBeNull(); }
});

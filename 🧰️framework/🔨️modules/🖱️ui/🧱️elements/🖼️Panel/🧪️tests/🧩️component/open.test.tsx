import { useRef, useState } from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { notePanelKeyboardOpenV1, usePanelKeyboardOpenV1 } from "../../⌨️keyboard-open/🟦️.ts";
import openings from "./open.json";

afterEach(cleanup);

function Example() {
  const [visible, setVisible] = useState(false);
  const body = useRef<HTMLDivElement>(null);
  const anchor = "top-left";
  const onKeyDown = usePanelKeyboardOpenV1({ root: document, anchor, visible, tabId: "tools", body, onClose: () => setVisible(false) });
  return <section onKeyDown={onKeyDown}>
    <button id="trigger" data-tab-id="tools" onClick={event => { notePanelKeyboardOpenV1(event, document, anchor); setVisible(true); }}>Tools</button>
    {visible && <div ref={body}><input type="search" id="search" onKeyDown={event => {
      if (event.key === "Escape" && event.currentTarget.value) {
        event.currentTarget.value = "";
        event.preventDefault();
      }
    }} /></div>}
  </section>;
}

it.each(openings)("opens with focus on $focus", async ({ detail, focus }) => {
  const view = render(<Example />);
  const button = view.getByRole("button");
  button.focus();
  fireEvent.click(button, { detail });
  await view.findByRole("searchbox");
  expect(document.activeElement?.id).toBe(focus);
  if (detail !== 0) {
    fireEvent.keyDown(button, { key: "Escape" });
    expect(view.queryByRole("searchbox")).not.toBeNull();
    return;
  }
  const field = view.getByRole("searchbox");
  fireEvent.change(field, { target: { value: "line" } });
  fireEvent.keyDown(field, { key: "Escape" });
  expect(view.queryByRole("searchbox")).toBe(field);
  expect(field).toHaveProperty("value", "");
  fireEvent.keyDown(document.activeElement!, { key: "Escape" });
  expect(view.queryByRole("searchbox")).toBeNull();
  expect(document.activeElement).toBe(button);
});

it("discards a keyboard request when a different tab opens at that anchor", () => {
  function Host() {
    const [visible, setVisible] = useState(false);
    const body = useRef<HTMLDivElement>(null);
    usePanelKeyboardOpenV1({ root: document, anchor: "top-left", tabId: "other", visible, body });
    return <><button data-tab-id="requested" onClick={event => {
      notePanelKeyboardOpenV1(event, document, "top-left");
      setVisible(true);
    }}>Tools</button>{visible && <div ref={body}><input type="search" /></div>}</>;
  }
  const view = render(<Host />);
  const button = view.getByRole("button");
  button.focus();
  fireEvent.click(button, { detail: 0 });
  expect(document.activeElement).toBe(button);
});

import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { useRef, useState } from "react";
import law from "./panel-keyboard-and-ellipsis.json";
import { ellipsisLabelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/➕️ellipsis-label/🟦️.ts";
import { notePanelKeyboardOpenV1, usePanelKeyboardOpenV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/⌨️keyboard-open/🟦️.ts";

afterEach(cleanup);

test.each(law.labels)("normalizes %s to %s", (source, expected) => {
  expect(ellipsisLabelV1(source)).toBe(expected);
});

test.each(law.panel)("$name", (example) => {
  const close = vi.fn();
  function PanelFixture() {
    const [visible, setVisible] = useState(false);
    const body = useRef<HTMLDivElement>(null);
    const onKeyDown = usePanelKeyboardOpenV1({
      root: document, anchor: "top-left", visible, tabId: example.tab, body,
      onClose: () => { close(); setVisible(false); },
    });
    return <div onKeyDown={onKeyDown}>
      <button data-tab-id="sheet" onClick={(event) => {
        notePanelKeyboardOpenV1(event, document, "top-left");
        if (example.move) event.currentTarget.ownerDocument.getElementById("panel-fixture-other")?.focus();
        setVisible(true);
      }}>Sheet tools</button>
      <button id="panel-fixture-other">Other control</button>
      {visible && <div ref={body} data-testid="body">
        {example.hidden && <div hidden><button>Hidden</button></div>}
        {!example.empty && <button onKeyDown={(event) => { if (example.prevent) event.preventDefault(); }}>First</button>}
      </div>}
    </div>;
  }
  const view = render(<PanelFixture />);
  const trigger = view.getByRole("button", { name: "Sheet tools" });
  trigger.focus();
  fireEvent.click(trigger, { detail: example.detail });
  const expected = example.destination === "first" ? view.getByRole("button", { name: "First" })
    : example.destination === "body" ? view.getByTestId("body")
    : example.destination === "other" ? view.getByRole("button", { name: "Other control" }) : trigger;
  expect(document.activeElement).toBe(expected);
  fireEvent.keyDown(expected, { key: "Escape" });
  expect(close).toHaveBeenCalledTimes(example.close ? 1 : 0);
  expect(document.activeElement).toBe(example.close ? trigger : expected);
});

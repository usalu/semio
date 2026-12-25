/** 🔎️ An app's declared find in a rendered document: the query field takes the keyboard once its panel mounts, and Escape gives it back to the canvas. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { focusAppFindFieldV1, installAppFindEscapeV1 } from "../../🔎️app-find/🟦️.ts";

afterEach(cleanup);

const find = { panelTabId: "notes.find", fieldKey: "notes-find.query" };

it("focuses and selects the query field, also when the panel mounts later", () => {
  const { container } = render(<div />);
  const paints: (() => void)[] = [];
  focusAppFindFieldV1(container, find.fieldKey, (work) => paints.push(work));
  expect(paints.length).toBe(1);
  const field = document.createElement("input");
  field.setAttribute("data-ui-node-key", find.fieldKey);
  field.value = "word";
  container.append(field);
  paints.shift()!();
  expect(document.activeElement).toBe(field);
  expect([field.selectionStart, field.selectionEnd]).toEqual([0, 4]);
});

it("returns Escape to the canvas that last held the keyboard", () => {
  const { container } = render(
    <div>
      <div data-window-instance-id="first" tabIndex={0} />
      <div data-window-instance-id="second" tabIndex={0} />
      <input data-ui-node-key="notes-find.query" />
      <input data-ui-node-key="other" />
    </div>,
  );
  const remove = installAppFindEscapeV1(document, find, (work) => work());
  const [field, other] = [...container.querySelectorAll("input")];
  const second = container.querySelector<HTMLElement>("[data-window-instance-id=second]")!;
  second.focus();
  other!.focus();
  fireEvent.keyDown(other!, { key: "Escape" });
  expect(document.activeElement).toBe(other);
  field!.focus();
  fireEvent.keyDown(field!, { key: "Escape" });
  expect(document.activeElement).toBe(second);
  remove();
});

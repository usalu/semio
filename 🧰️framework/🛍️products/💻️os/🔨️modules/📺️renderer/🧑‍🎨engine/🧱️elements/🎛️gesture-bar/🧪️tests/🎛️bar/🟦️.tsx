/** 🎛️ Touch gets the keys of a gesture on screen; a mouse does not, and the bar stays off the half being drawn on. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { GestureBarV1, gestureCommandsOfActionsV1, registerGestureCommandSourceV1, touchAddsToSelectionV1 } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🗝️commands.json";

afterEach(cleanup);

const press = (pointerType: string, clientY: number) => {
  const event = new MouseEvent("pointerdown", { bubbles: true, clientY });
  Object.defineProperty(event, "pointerType", { value: pointerType });
  act(() => void window.dispatchEvent(event));
};
const surface = { current: { getBoundingClientRect: () => new DOMRect(0, 0, 400, 300) } as Element };

for (const row of fixture) it(row.id, () => {
  const commands = gestureCommandsOfActionsV1({ keybindings: row.keybindings.map(([keys, action]) => ({ keys: keys!, action: { action: action! } })), actions: row.actions.map((id) => ({ id, label: id })) });
  expect(commands.map((command) => [command.id, command.actionId])).toEqual(row.commands);
});

it("shows the commands only for a running gesture or a Tab target after touch, away from the finger", () => {
  const ran: string[] = [];
  const unregister = registerGestureCommandSourceV1((windowId) => (["cancel", "back", "next", "done"] as const).map((id) => ({ id, actionId: id, label: id.toUpperCase(), run: () => void ran.push(`${windowId} ${id}`) })));
  const view = (running: boolean, cycle: boolean) => <GestureBarV1 windowId="plan" running={running} cycle={cycle} surface={surface} />;
  const { container, rerender } = render(view(true, false));
  const bar = () => container.querySelector("[data-gesture-bar]");
  const keys = () => [...container.querySelectorAll("[data-gesture-command]")].map((button) => button.getAttribute("data-gesture-command"));
  press("mouse", 250);
  expect(bar()).toBeNull();
  press("touch", 250);
  expect([bar()?.getAttribute("role"), bar()?.getAttribute("data-gesture-bar"), Boolean(bar()?.getAttribute("aria-label"))]).toEqual(["toolbar", "top", true]);
  expect(keys()).toEqual(["cancel", "back", "next", "done", "add"]);
  for (const button of container.querySelectorAll("button")) expect(button.className).toContain("min-h-11 min-w-11");
  fireEvent.click(container.querySelector('[data-gesture-command="next"]')!);
  expect(ran).toEqual(["plan next"]);
  const add = () => container.querySelector('[data-gesture-command="add"]')!;
  fireEvent.click(add());
  expect([add().getAttribute("aria-pressed"), touchAddsToSelectionV1("plan")]).toEqual(["true", true]);
  press("touch", 40);
  expect(bar()?.getAttribute("data-gesture-bar")).toBe("bottom");
  rerender(view(false, true));
  expect(keys()).toEqual(["cancel", "next", "add"]);
  rerender(view(false, false));
  expect([bar(), touchAddsToSelectionV1("plan")]).toEqual([null, false]);
  unregister();
});

it("offers only add and clear for a selection under the select tool, until a mouse or pen is used", () => {
  let cleared = 0;
  const unregister = registerGestureCommandSourceV1(() => [{ id: "cancel", actionId: "canvasEscape", label: "Cancel", run: () => {} }]);
  const { container } = render(<GestureBarV1 windowId="plan" running={false} cycle={false} clear={() => void cleared++} surface={surface} />);
  const keys = () => [...container.querySelectorAll("[data-gesture-command]")].map((button) => button.getAttribute("data-gesture-command"));
  press("touch", 40);
  expect(keys()).toEqual(["add", "clear"]);
  fireEvent.click(container.querySelector('[data-gesture-command="add"]')!);
  fireEvent.click(container.querySelector('[data-gesture-command="clear"]')!);
  expect([cleared, touchAddsToSelectionV1("plan")]).toEqual([1, true]);
  press("pen", 40);
  expect([keys(), touchAddsToSelectionV1("plan")]).toEqual([[], false]);
  unregister();
});

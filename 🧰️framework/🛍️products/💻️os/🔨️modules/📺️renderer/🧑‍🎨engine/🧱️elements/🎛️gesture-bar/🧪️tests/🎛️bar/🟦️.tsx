/** 🎛️ Touch gets the keys of a gesture on screen; a mouse does not, and the bar stays off the half being drawn on. */
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { GestureBarV1, gestureCommandBindingV1, gestureCommandsOfActionsV1, registerGestureCommandSourceV1, touchAddsToSelectionV1 } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🗝️commands.json";
import bindingArgs from "../🧫️fixtures/back-binding.json";
import doneBinding from "../🧫️fixtures/done-binding.json";

import owners from "../../../🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/owners.json";

afterEach(cleanup);

it("isolates touches, command delivery and additive selection across shells with the same window name", () => {
  const calls: string[] = [];
  const hosts = owners.filter(row => row.window === "plan").map(row => {
    const owner = {};
    const root = document.createElement("section");
    document.body.append(root);
    const remove = registerGestureCommandSourceV1(() => [{ id: "cancel", actionId: "canvasEscape", label: row.shell, run: () => { calls.push(row.shell); } }], owner);
    const view = render(<GestureBarV1 owner={owner} windowId={row.window} running={row.running} cycle={row.cycle} surface={{ current: root }} />, { container: root });
    return { owner, root, remove, view };
  });
  const [left, right] = hosts;
  try {
    press("touch", 40, left!.root);
    expect(right!.root.querySelector("[data-gesture-bar]")).toBeNull();
    const commands = (root: HTMLElement) => Array.from(root.querySelectorAll('[data-gesture-command="cancel"]'), button => button.textContent);
    expect(commands(left!.root)).toEqual(["left"]);
    fireEvent.click(left!.root.querySelector('[data-gesture-command="add"]')!);
    press("touch", 60, right!.root);
    expect(commands(right!.root)).toEqual(["right"]);
    expect(right!.root.querySelector('[data-gesture-command="add"]')?.getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(right!.root.querySelector('[data-gesture-command="cancel"]')!);
    expect(calls).toEqual(["right"]);
    expect(touchAddsToSelectionV1("plan", left!.owner)).toBe(true);
    left!.view.unmount();
    expect(touchAddsToSelectionV1("plan", left!.owner)).toBe(false);
  } finally {
    for (const host of hosts) {
      host.view.unmount();
      host.remove();
      host.root.remove();
    }
  }
});

const press = (pointerType: string, clientY: number, target: EventTarget = surface.current) => {
  const event = new MouseEvent("pointerdown", { bubbles: true, clientY });
  Object.defineProperty(event, "pointerType", { value: pointerType });
  act(() => void target.dispatchEvent(event));
};
const surface = { current: document.createElement("section") };
surface.current.getBoundingClientRect = () => new DOMRect(0, 0, 400, 300);

for (const row of fixture) it(row.id, () => {
  const commands = gestureCommandsOfActionsV1({ keybindings: row.keybindings.map(([keys, action]) => ({ keys: keys!, action: { action: action! } })), actions: row.actions.map((id) => ({ id, label: id })) });
  expect(commands.map((command) => [command.id, command.actionId])).toEqual(row.commands);
});

it("shows the commands only for a running gesture or a Tab target after touch, away from the finger", () => {
  const ran: string[] = [];
  const unregister = registerGestureCommandSourceV1((windowId) => (["cancel", "back", "next", "done"] as const).map((id) => ({ id, actionId: id, label: id.toUpperCase(), run: () => void ran.push(`${windowId} ${id}`) })), surface);
  const view = (running: boolean, cycle: boolean) => <GestureBarV1 owner={surface} windowId="plan" running={running} cycle={cycle} surface={surface} />;
  const { container, rerender } = render(view(true, false));
  const bar = () => container.querySelector("[data-gesture-bar]");
  const keys = () => [...container.querySelectorAll("[data-gesture-command]")].map((button) => button.getAttribute("data-gesture-command"));
  press("mouse", 250);
  expect(bar()).toBeNull();
  press("touch", 250);
  expect([bar()?.getAttribute("role"), bar()?.getAttribute("data-gesture-bar"), Boolean(bar()?.getAttribute("aria-label"))]).toEqual(["toolbar", "top", true]);
  expect(keys()).toEqual(["cancel", "back", "next", "done", "add"]);
  expect(bar()?.hasAttribute("data-shared-border-wrap")).toBe(true);
  for (const button of container.querySelectorAll("button")) expect(button.className).toContain("min-h-11 min-w-11");
  fireEvent.click(container.querySelector('[data-gesture-command="next"]')!);
  expect(ran).toEqual(["plan next"]);
  const add = () => container.querySelector('[data-gesture-command="add"]')!;
  fireEvent.click(add());
  expect([add().getAttribute("aria-pressed"), touchAddsToSelectionV1("plan", surface)]).toEqual(["true", true]);
  press("touch", 40);
  expect(bar()?.getAttribute("data-gesture-bar")).toBe("bottom");
  rerender(view(false, true));
  expect(keys()).toEqual(["cancel", "next", "add"]);
  rerender(<GestureBarV1 owner={surface} windowId="world" running cycle surface={surface} />);
  expect(bar()).toBeNull();
  rerender(view(false, false));
  expect([bar(), touchAddsToSelectionV1("plan", surface)]).toEqual([null, false]);
  act(unregister);
});

it("offers only add and clear for a selection under the select tool, until a mouse or pen is used", () => {
  let cleared = 0;
  const unregister = registerGestureCommandSourceV1(() => [{ id: "cancel", actionId: "canvasEscape", label: "Cancel", run: () => {} }], surface);
  const { container } = render(<GestureBarV1 owner={surface} windowId="plan" running={false} cycle={false} clear={() => void cleared++} surface={surface} />);
  const keys = () => [...container.querySelectorAll("[data-gesture-command]")].map((button) => button.getAttribute("data-gesture-command"));
  press("touch", 40);
  expect(keys()).toEqual(["add", "clear"]);
  fireEvent.click(container.querySelector('[data-gesture-command="add"]')!);
  fireEvent.click(container.querySelector('[data-gesture-command="clear"]')!);
  expect([cleared, touchAddsToSelectionV1("plan", surface)]).toEqual([1, true]);
  press("pen", 40);
  expect([keys(), touchAddsToSelectionV1("plan", surface)]).toEqual([[], false]);
  act(unregister);
});

it("Draw touch gestures can remove the last draft anchor", () => {
  const row = fixture.find(entry => entry.id === "Draw canvas exposes Back while drawing a draft")!;
  const commands = gestureCommandsOfActionsV1({ keybindings: row.keybindings.map(([keys, action]) => ({ keys: keys!, action: { action: action! } })), actions: row.actions.map(id => ({ id, label: id })) });
  const called: string[] = [], unregister = registerGestureCommandSourceV1(() => commands.map(command => ({...command,run:() => called.push(command.actionId)})), surface);
  const {container} = render(<GestureBarV1 owner={surface} windowId="plan" running cycle={false} surface={surface} />);
  try {
    press("touch", 250);const back = container.querySelector<HTMLButtonElement>('[data-gesture-command="back"]');expect(back).not.toBeNull();
    fireEvent.click(back!);
    using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table actions (name text)");
    sqlite.prepare("insert into actions values (?)").run(row.commands.find(([id]) => id === "back")![1]!);
    const expected = sqlite.prepare("select name from actions").get() as {name:string};
    expect(called).toEqual([expected.name]);
  } finally { act(unregister); }
});

it("touch Back keeps the exact Backspace binding arguments", () => {
  const command = gestureCommandsOfActionsV1({keybindings:bindingArgs.bindings,actions:bindingArgs.actions})[0]!;
  const binding = gestureCommandBindingV1(bindingArgs.bindings, command);
  using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table bindings (key text, operation text)");
  for (const row of bindingArgs.bindings) sqlite.prepare("insert into bindings values (?, ?)").run(row.keys,row.action.args.operation);
  const expected = sqlite.prepare("select operation from bindings where key = 'backspace'").get() as {operation:string};
  expect([command.id,binding?.action.args.operation]).toEqual(["back",expected.operation]);
});

it("Draw touch Done completes the draft after Enter is remapped", () => {
  const row = fixture.find(entry => entry.id === "Draw retains touch Done after Enter is remapped")!;
  const commands = gestureCommandsOfActionsV1({ keybindings: row.keybindings.map(([keys, action]) => ({ keys: keys!, action: { action: action! } })), actions: row.actions.map(id => ({ id, label: id })) });
  const called: string[] = [], unregister = registerGestureCommandSourceV1(() => commands.map(command => ({...command,run:() => called.push(command.actionId)})), surface);
  const {container} = render(<GestureBarV1 owner={surface} windowId="plan" running cycle={false} surface={surface} />);
  try {
    press("touch", 250);const done = container.querySelector<HTMLButtonElement>('[data-gesture-command="done"]');expect(done).not.toBeNull();
    fireEvent.click(done!);
    using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table actions (name text)");
    sqlite.prepare("insert into actions values (?)").run(row.commands.find(([id]) => id === "done")![1]!);
    const expected = sqlite.prepare("select name from actions").get() as {name:string};
    expect(called).toEqual([expected.name]);
  } finally { act(unregister); }
});

it("touch Done keeps the remapped draft action arguments", () => {
  const command = gestureCommandsOfActionsV1({keybindings:doneBinding.bindings,actions:doneBinding.actions})[0]!;
  const binding = gestureCommandBindingV1(doneBinding.bindings,command);
  using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table actions (name text, operation text)");
  for (const row of doneBinding.bindings) sqlite.prepare("insert into actions values (?, ?)").run(row.action.action,row.action.args.operation);
  const expected = sqlite.prepare("select operation from actions where name = 'canvasCommitDraft'").get() as {operation:string};
  expect([command.id,binding?.action.args.operation]).toEqual(["done",expected.operation]);
});

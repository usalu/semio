// @vitest-environment jsdom
/** ✏️ A pristine rename follows a newer published name instead of restoring the old one. */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { Tree } from "../../🟦️.tsx";
import { TreeRenameInput } from "../../✏️rename/🟦️.tsx";
import fixture from "./🔣️pristine.json";
afterEach(cleanup);
it("does not undo a published rename when the untouched field blurs", () => {
  const done = vi.fn();
  const view = render(<TreeRenameInput value={fixture.original} label={fixture.original} onDone={done} />);
  const input = screen.getByRole("textbox") as HTMLInputElement;
  view.rerender(<TreeRenameInput value={fixture.published} label={fixture.published} onDone={done} />);
  const shown = input.value;
  fireEvent.blur(input);
  expect(done).toHaveBeenCalledExactlyOnceWith(null, false);
  expect(shown).toBe(fixture.published);
});
it("preserves a locally edited draft when the published value changes", () => {
  const done = vi.fn();
  const view = render(<TreeRenameInput value={fixture.original} label={fixture.original} onDone={done} />);
  const input = screen.getByRole("textbox") as HTMLInputElement;
  fireEvent.change(input, { target:{ value:fixture.edited } });
  view.rerender(<TreeRenameInput value={fixture.published} label={fixture.published} onDone={done} />);
  expect(input.value).toBe(fixture.edited);
  fireEvent.keyDown(input, { key:"Escape" });
  expect(done).toHaveBeenCalledExactlyOnceWith(null, true);
});

it("follows a newer name after the user restores the published value", () => {
  const done = vi.fn();
  const view = render(<TreeRenameInput value={fixture.original} label={fixture.original} onDone={done} />);
  const input = screen.getByRole("textbox") as HTMLInputElement;
  fireEvent.change(input, { target:{ value:fixture.edited } });
  fireEvent.change(input, { target:{ value:fixture.original } });
  view.rerender(<TreeRenameInput value={fixture.published} label={fixture.published} onDone={done} />);
  expect(input.value).toBe(fixture.published);
  fireEvent.keyDown(input, { key:"Enter" });
  expect(done).toHaveBeenCalledExactlyOnceWith(null, true);
});

it("does not dispatch a stale name from the mounted layer tree", () => {
  const commit = vi.fn();
  const sections = (name:string) => [{ id:"layers", label:"Layers", defaultOpen:true, items:[{ id:"layer-p", label:name, rename:{ value:name, commit } }] }];
  const view = render(<Tree sections={sections(fixture.original)} />);
  const layer = screen.getByRole("treeitem", { name:fixture.original });
  layer.focus(); fireEvent.keyDown(layer, { key:"F2" });
  const input = screen.getByRole("textbox") as HTMLInputElement;
  view.rerender(<Tree sections={sections(fixture.published)} />);
  expect(input.value).toBe(fixture.published);
  fireEvent.blur(input);
  expect(commit).not.toHaveBeenCalled();
});

it("accepts the original name as a new edit after publication changes", () => {
  const done = vi.fn();
  const view = render(<TreeRenameInput value={fixture.original} label={fixture.original} onDone={done} />);
  const input = screen.getByRole("textbox") as HTMLInputElement;
  view.rerender(<TreeRenameInput value={fixture.published} label={fixture.published} onDone={done} />);
  fireEvent.change(input, { target: { value: fixture.original } });
  expect(input.value).toBe(fixture.original);
  fireEvent.keyDown(input, { key: "Enter" });
  expect(done).toHaveBeenCalledExactlyOnceWith(fixture.original, true);
});

// @vitest-environment jsdom
/** 🔽️ A layer selection change retires an open inspector selector. */
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { SelectView } from "../../✍️input-views/🟦️.tsx";
import fixture from "./🔣️.json";
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
const record = (layer:string) => ({ id:1, key:"inspector.blend", accessibility:{label:"Blend mode"}, component:{type:"select", value:fixture.initial, items:[{value:fixture.initial,label:"Normal"},{value:fixture.choice,label:"Multiply"}]}, bindings:[{trigger:"change",action:{name:"patchLayers"},args:{field:fixture.field,layerIds:[layer]}}] });
const context = (dispatch:ReturnType<typeof vi.fn>) => ({ controls:{surface:()=>"raster", value:()=>undefined, disabled:()=>false, dispatch} });
for (const retarget of [false,true]) it(`keeps selector only for the same target, changed=${retarget}`, () => {
  const dispatch = vi.fn(), ctx = context(dispatch);
  const view = render(<SelectView record={record(fixture.original) as never} context={ctx as never} />);
  const trigger = screen.getByRole("combobox", { name:"Blend mode" });
  fireEvent.click(trigger);
  expect(screen.getByRole("listbox")).toBeTruthy();
  const option = screen.getByRole("option", {name:"Multiply"});
  view.rerender(<SelectView record={record(retarget ? fixture.next : fixture.original) as never} context={ctx as never} />);
  if (retarget) {
    const listbox = screen.queryByRole("listbox");
    fireEvent.click(option);
    expect(dispatch).not.toHaveBeenCalled();
    expect(listbox).toBeNull();
    expect(document.activeElement).toBe(trigger);
    fireEvent.keyDown(trigger, { key:"ArrowDown" });
    const reopened = screen.getByRole("listbox");
    fireEvent.keyDown(reopened, { key:"ArrowDown" });
    fireEvent.keyDown(reopened, { key:"Enter" });
    expect(dispatch).toHaveBeenCalledTimes(1);
    expect(dispatch.mock.calls[0]![0].bindings[0].args.layerIds).toEqual([fixture.next]);
  } else {
    fireEvent.click(option);
    expect(dispatch).toHaveBeenCalledTimes(1);
    expect(dispatch.mock.calls[0]![0].bindings[0].args.layerIds).toEqual([fixture.original]);
    expect(dispatch.mock.calls[0]![2]).toBe(fixture.choice);
  }
});

it("does not resurrect a selector after returning to a previous document owner", () => {
  const dispatch = vi.fn(), ctx = context(dispatch);
  const first = { ...ctx, localDocumentOwner:{ id:"first" } }, second = { ...ctx, localDocumentOwner:{ id:"second" } };
  const view = render(<SelectView record={record(fixture.original) as never} context={first as never} />);
  fireEvent.click(screen.getByRole("combobox", { name:"Blend mode" }));
  expect(screen.getByRole("listbox")).toBeTruthy();
  view.rerender(<SelectView record={record(fixture.original) as never} context={second as never} />);
  expect(screen.queryByRole("listbox")).toBeNull();
  view.rerender(<SelectView record={record(fixture.original) as never} context={first as never} />);
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(dispatch).not.toHaveBeenCalled();
});

// @vitest-environment jsdom
/** 🎯️ Completing rename does not reclaim focus that the user moved elsewhere. */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { Tree } from "../../🟦️.tsx";
import fixture from "./🔣️focus.json";
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
for (const key of ["Enter","Escape"]) for (const moved of [false,true]) it(`restores focus after ${key} only when focus stayed with rename, moved=${moved}`, () => {
  const frames: FrameRequestCallback[] = [];
  vi.stubGlobal("requestAnimationFrame", (callback:FrameRequestCallback) => { frames.push(callback); return frames.length; });
  const commit = vi.fn();
  const sections = [{ id:"layers", label:fixture.section, defaultOpen:true, items:[{id:"a",label:fixture.first,rename:{value:fixture.first,commit}},{id:"b",label:fixture.second}] }];
  render(<Tree sections={sections} />);
  const first = screen.getByRole("treeitem", { name:fixture.first }), second = screen.getByRole("treeitem", { name:fixture.second });
  first.focus(); fireEvent.keyDown(first, { key:"F2" });
  const input = screen.getByRole("textbox");
  fireEvent.change(input, { target:{value:fixture.edited} });
  fireEvent.keyDown(input, { key });
  if (key === "Enter") expect(commit).toHaveBeenCalledExactlyOnceWith(fixture.edited);
  else expect(commit).not.toHaveBeenCalled();
  if (moved) second.focus();
  act(() => { for (const frame of frames.splice(0)) frame(0); });
  expect(document.activeElement).toBe(moved ? second : first);
});

import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { render, cleanup, fireEvent } from "@semio-tech/ui-react/test";
import { readFileSync } from "node:fs";
import { inRange } from "lodash";
import Ajv from "ajv";
import { inkCanvasEditingFixtureUrl } from "@semio-tech/ui/testing/fixtures";
import { InkTextEditorOverlay } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx";
import law from "./🧫️text-toolbar-viewport.json";
afterEach(()=>{cleanup();vi.restoreAllMocks()});
it("places the independent toolbar inside the canvas and keeps controls reachable without camera scaling",()=>{
 expect(new Ajv().validate({type:"object",required:["viewport","insets","camera","block","minimumTarget","buttons"]},law)).toBe(true);
 const block={...JSON.parse(readFileSync(inkCanvasEditingFixtureUrl,"utf8")).document.blocks[0],...law.block};const commit=vi.fn();
 const view=render(createElement(InkTextEditorOverlay,{block,camera:law.camera,viewport:law.viewport,insets:law.insets,onCommit:commit,onCancel:()=>{}} as any));
 const toolbar=view.getByRole("group"),editor=view.getByRole("textbox"),buttons=toolbar.querySelectorAll("button");
 expect(buttons).toHaveLength(law.buttons);expect(toolbar.contains(editor)).toBe(false);expect(toolbar.style.transform).toBe("");
 expect(inRange(parseFloat(toolbar.style.left),0,law.viewport[0])).toBe(true);expect(inRange(parseFloat(toolbar.style.top),law.insets.top,law.viewport[1]-law.insets.bottom)).toBe(true);
 expect(parseFloat(toolbar.style.left)+parseFloat(toolbar.style.width)).toBeLessThanOrEqual(law.viewport[0]);
 for(const button of buttons){expect(parseFloat(button.style.minWidth)).toBeGreaterThanOrEqual(law.minimumTarget);expect(parseFloat(button.style.minHeight)).toBeGreaterThanOrEqual(law.minimumTarget)}
 fireEvent.blur(editor,{relatedTarget:buttons[0]});expect(commit).not.toHaveBeenCalled();fireEvent.blur(buttons[0],{relatedTarget:editor});expect(commit).not.toHaveBeenCalled();
});

it("F10 enters the toolbar and Escape restores the owned range without cancelling",()=>{
 const block=JSON.parse(readFileSync(inkCanvasEditingFixtureUrl,"utf8")).document.blocks[0],cancel=vi.fn(),commit=vi.fn();
 const view=render(createElement(InkTextEditorOverlay,{block,camera:law.camera,viewport:law.viewport,insets:law.insets,onCommit:commit,onCancel:cancel} as any));
 const editor=view.getByRole("textbox"),buttons=view.getByRole("group").querySelectorAll("button"),text=editor.querySelector("div")!.firstChild!,range=document.createRange(),selection=window.getSelection()!;
 range.setStart(text,0);range.setEnd(text,1);selection.removeAllRanges();selection.addRange(range);
 fireEvent.keyDown(editor,{key:"F10"});expect(document.activeElement).toBe(buttons[0]);
 (buttons[1] as HTMLButtonElement).focus();fireEvent.keyDown(buttons[1],{key:"Escape"});expect(document.activeElement).toBe(editor);expect(selection.toString()).toBe("a");expect(cancel).not.toHaveBeenCalled();expect(commit).not.toHaveBeenCalled();
});

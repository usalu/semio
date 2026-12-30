// @vitest-environment jsdom
import { createElement } from "react";
import { render, fireEvent, cleanup } from "@testing-library/react";
import { expect, it, vi, afterEach } from "vitest";
import { CompletionChoices } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx";
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🪪️WasmSessionLoader/🟦️.tsx", () => ({createEditorSession: async () => ({})}));
afterEach(cleanup);
it("connects the editor listbox, selected option and pointer choice",()=>{const apply=vi.fn(),items=[{label:"alpha",detail:"A"},{label:"beta",insertText:"b"}];const view=render(createElement(CompletionChoices,{popupId:"editor",editorName:"Document",position:{x:12,y:34},completions:items,completionIndex:1,applyCompletion:apply}));const list=view.getByRole("listbox"),options=view.getAllByRole("option");expect(list.id).toBe("editor-completions");expect(options[1]?.id).toBe("editor-completion-1");expect(options[1]?.getAttribute("aria-selected")).toBe("true");fireEvent.mouseDown(options[0]!);fireEvent.click(options[0]!);expect(apply).toHaveBeenCalledWith(items[0]);});

it("applies actual completion and previews then commits and cancels rename",async()=>{
 const {renderHook,act}=await import("@testing-library/react");
 const {useEditorCompletionsRenameAndMenu}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/🟦️.ts");
 const session={text:()=>"foo foo",caret:()=>3,setSelectionRange:vi.fn(),replaceSelection:vi.fn(),setText:vi.fn(),setSelectionOccurrencesJson:vi.fn(),setExtraCaretsJson:vi.fn(),caretWorldJson:()=>"null"};const dispatch=vi.fn(),emitSelection=vi.fn(),renameActiveRef={current:false};
 const core:any={scene:{buffer:"foo foo",language:"",completionsJson:JSON.stringify([{label:"foobar"}]),renameJson:JSON.stringify({name:"foo",occurrences:[{start:0,end:3},{start:4,end:7}]})},sessionRef:{current:session},caretCadenceRef:{current:null},renameActiveRef,dispatch,emitSelection,setSessionEpoch:()=>{}};
 const {result}=renderHook(()=>useEditorCompletionsRenameAndMenu(core));
 act(()=>result.current.openCompletions());expect(result.current.completionsOpen).toBe(true);
 act(()=>result.current.applyCompletion(result.current.completions[0]!));expect(session.setSelectionRange).toHaveBeenCalledWith(0,3);expect(session.replaceSelection).toHaveBeenCalledWith("foobar");expect(result.current.completionsOpen).toBe(false);
 act(()=>result.current.startRename());expect(renameActiveRef.current).toBe(true);act(()=>result.current.updateRenamePreview("bar"));expect(session.setText).toHaveBeenCalledWith("bar bar");act(()=>result.current.commitRename());expect(dispatch).toHaveBeenCalledOnce();expect(renameActiveRef.current).toBe(false);
 act(()=>result.current.startRename());act(()=>result.current.cancelRename());expect(session.setText).toHaveBeenLastCalledWith("foo foo");expect(renameActiveRef.current).toBe(false);
 act(()=>result.current.setContextMenu({position:{x:4,y:5},items:[]} as any));expect(result.current.contextMenu?.position).toEqual({x:4,y:5});act(()=>result.current.dismissContextMenu());expect(result.current.contextMenu).toBeNull();
});

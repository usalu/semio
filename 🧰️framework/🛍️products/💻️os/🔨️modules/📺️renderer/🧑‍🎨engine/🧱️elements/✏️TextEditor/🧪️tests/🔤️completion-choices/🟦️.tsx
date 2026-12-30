// @vitest-environment jsdom
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, test, vi } from "vitest";
import { CompletionChoices } from "../../🔤️completions-rename-and-menu/choices.tsx";
import law from "./🔣️.json" with { type: "json" };
afterEach(cleanup);
test("the chosen completion retains focus and publishes the selected item", () => {
 const apply = vi.fn(), editor = document.createElement("textarea"); document.body.append(editor); editor.focus();
 try {
  const view = render(<CompletionChoices popupId={law.popupId} editorName={law.editorName} position={law.position} completions={law.items} completionIndex={law.active} applyCompletion={apply}/>);
  const list = view.getByRole("listbox", { name: law.editorName }); expect(list.id).toBe(`${law.popupId}-completions`);
  const options = [...view.container.querySelectorAll<HTMLElement>("[role=option]")]; expect(options.map(item => item.getAttribute("aria-selected"))).toEqual(["false", "true"]); expect(options[1]!.id).toBe(`${law.popupId}-completion-1`);
  expect(fireEvent.pointerDown(options[1]!)).toBe(false); expect(document.activeElement).toBe(editor); fireEvent.click(options[1]!); expect(apply).toHaveBeenCalledExactlyOnceWith(law.items[1]);
 } finally { editor.remove(); }
});

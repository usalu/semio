/** 🔍️ A text left in an unfocused command line is not what Enter in the viewport means, and Escape empties the line. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { filterSearchPossibles, routeEngagementKey, routeWindowSearchEscape, Search, type SearchSpec } from "../../🟦️.tsx";

const line = (value: string): HTMLInputElement => {
  document.body.innerHTML = `<div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" /></div><div data-engagement-viewport tabindex="0"></div></div>`;
  const field = document.querySelector("input")!;
  field.value = value;
  return field;
};
const viewport = (): HTMLElement => document.querySelector<HTMLElement>("[data-engagement-viewport]")!;
const spec = () => {
  const taken = { submit: vi.fn(), change: vi.fn(), abort: vi.fn(), confirm: vi.fn() };
  const search: SearchSpec = { sessionActive: true, input: { id: "search-input", value: "", onChange: taken.change, onSubmit: taken.submit, onAbort: taken.abort }, possibles: [{ id: "confirm", label: "Confirm", shortcut: "Enter", onSelect: taken.confirm }] };
  return { search, taken };
};
const press = (key: string, target: EventTarget) => ({ key, target, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, defaultPrevented: false, isComposing: false });

describe("window search line", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("confirms the running tool on Enter instead of submitting the text of an unfocused line", () => {
    line("box");
    const { search, taken } = spec();
    routeEngagementKey(search, press("Enter", viewport()));
    expect(taken.confirm).toHaveBeenCalledTimes(1);
    expect(taken.submit).not.toHaveBeenCalled();
  });

  it("submits the text while the line has the focus", () => {
    const field = line("2.5");
    field.focus();
    const { search, taken } = spec();
    routeEngagementKey(search, press("Enter", viewport()));
    expect(taken.submit).toHaveBeenCalledWith("2.5");
  });

  it("lets Enter act on the text as it stands, not on what the list was computed from", () => {
    const chosen: string[] = [];
    const submit = vi.fn();
    const view = render(<Search active input={{ id: "search-input", onSubmit: submit }} possibles={["Surface", "Sphere"].map((label) => ({ id: label.toLowerCase(), label, onSelect: () => chosen.push(label) }))} />);
    const field = view.container.querySelector("input")!;
    fireEvent.change(field, { target: { value: "s" } });
    field.value = "sphere";
    fireEvent.keyDown(field, { key: "Enter" });
    expect(chosen).toEqual(["Sphere"]);
    expect(submit).not.toHaveBeenCalled();
  });

  it("empties the line when Escape ends the tool from outside it", () => {
    line("box");
    const sent: string[] = [];
    document.body.addEventListener("ui-search-line-draft", (event) => sent.push((event as CustomEvent<{ text: string }>).detail.text));
    const { search, taken } = spec();
    expect(routeWindowSearchEscape(search, press("Escape", viewport()), { chromeVisible: true, actionActive: true })).toBe(true);
    expect(sent).toEqual([""]);
    expect(taken.abort).toHaveBeenCalledTimes(1);
  });
});

describe("window search line field", () => {
  afterEach(cleanup);

  it("stays empty after Escape although the program still publishes the old text", () => {
    const onAbort = vi.fn();
    const view = render(<Search active input={{ id: "search-input", value: "zzz", onChange: vi.fn(), onAbort }} />);
    const field = view.container.querySelector("input")!;
    expect(field.value).toBe("zzz");
    fireEvent.keyDown(field, { key: "Escape" });
    expect(field.value).toBe("");
    expect(onAbort).toHaveBeenCalledTimes(1);
  });
});

describe("commands of the palette in the window search", () => {
  const typedLine = () => {
    const tool = vi.fn();
    const command = vi.fn();
    const submit = vi.fn();
    const search: SearchSpec = {
      input: { onSubmit: submit },
      possibles: [
        { id: "building.placeWall", label: "Wall", detail: "w", onSelect: tool },
        { id: "shape.move", label: "Move", detail: "m", onSelect: tool },
        { id: "command.group", label: "Gruppieren", command: true, keys: "Cmd+G", onSelect: command },
        { id: "command.moveSelection", label: "Move Selection", command: true, onSelect: command },
        { id: "command.wireframe", label: "Show Wireframe", command: true, onSelect: command },
      ],
    };
    const view = render(<Search {...search} />);
    const field = view.container.querySelector("input")!;
    const type = (value: string, key: string) => {
      fireEvent.change(field, { target: { value } });
      fireEvent.keyDown(field, { key });
    };
    return { type, tool, command, submit };
  };

  it("keeps Enter on a tool name or alias for the tool", () => {
    for (const draft of ["w", "wall", "move", "m"]) {
      const { type, tool, command } = typedLine();
      type(draft, "Enter");
      expect(tool).toHaveBeenCalledTimes(1);
      expect(command).not.toHaveBeenCalled();
      cleanup();
    }
  });

  it("runs the command a name in the reader's language names, where no tool does", () => {
    for (const draft of ["grupp", "show wire", "wirefr"]) {
      const { type, command, submit } = typedLine();
      type(draft, "Enter");
      expect(command).toHaveBeenCalledTimes(1);
      expect(submit).not.toHaveBeenCalled();
      cleanup();
    }
  });

  it("sends a typed line that names nothing to the program", () => {
    const { type, tool, command, submit } = typedLine();
    type("move 50 25", "Enter");
    expect(submit).toHaveBeenCalledWith("move 50 25");
    expect(tool).not.toHaveBeenCalled();
    expect(command).not.toHaveBeenCalled();
  });

  it("leaves Space in a typed line to the text when only a command matches", () => {
    const { type, command } = typedLine();
    type("show", " ");
    expect(command).not.toHaveBeenCalled();
  });
});

describe("the ranking of command rows", () => {
  it("lists tools first and then the commands the query names", () => {
    const rows = [{ id: "command.moveSelection", label: "Move Selection", command: true }, { id: "shape.move", label: "Move" }, { id: "command.group", label: "Group Selection", command: true }];
    expect(filterSearchPossibles("mo", rows).map((row) => row.id)).toEqual(["shape.move", "command.moveSelection"]);
    expect(filterSearchPossibles("", rows).map((row) => row.id)).toEqual(["shape.move", "command.moveSelection", "command.group"]);
    expect(filterSearchPossibles("group", rows).map((row) => row.id)).toEqual(["command.group"]);
    expect(filterSearchPossibles("election", rows)).toEqual([]);
  });
});

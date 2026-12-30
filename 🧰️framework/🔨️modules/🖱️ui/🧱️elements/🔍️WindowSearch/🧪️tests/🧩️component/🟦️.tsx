/** 🔍️ A text left in an unfocused command line is not what Enter in the viewport means, and Escape empties the line. */
import { registerShellActivityRoot } from "../../../../🔨️modules/🐚️shell-input/🟦️.ts";
import nested from "./nested-search.json";
import owners from "./key-owners.json";
import completions from "./completion-keys.json";
import confirmation from "./confirmation.json";
import ownership from "./ownership.json";
import navigation from "./navigation.json";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { isWindowSearchTypingTarget, ownsEditorKeyTarget, searchConfirmedRow, filterSearchPossibles, routeEngagementKey, routeWindowSearchEscape, routeWindowSearchKeydown, routeWindowSearchSpace, focusActiveSearchInput, queryWindowSearchInput, Search, type SearchSpec } from "../../🟦️.tsx";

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

  it("keeps a standalone editor out of the only shell search on the page", () => {
    const field = line("");
    const editor = document.createElement("section");
    editor.setAttribute("data-editor-key-owner", "");
    document.body.appendChild(editor);
    expect(queryWindowSearchInput(true, editor)).toBeNull();
    expect(ownsEditorKeyTarget(editor, document.body)).toBe(false);
    field.closest('[data-slot="window"]')!.remove();
    expect(ownsEditorKeyTarget(editor, document.body)).toBe(true);
  });

  it("uses the registered shell when a page has no shell attributes", () => {
    const field = line("");
    const root = document.createElement("section");
    const inner = document.createElement("section");
    inner.append(field.closest('[data-slot="window"]')!.cloneNode(true));
    root.append(inner, field.closest('[data-slot="window"]')!);
    document.body.append(root);
    const release = registerShellActivityRoot(root);
    const releaseChild = registerShellActivityRoot(inner);
    try {
      expect(queryWindowSearchInput(true, document.body)).toBe(field);
      expect(queryWindowSearchInput(true, inner)).toBe(inner.querySelector("input"));
    } finally {
      releaseChild();
      release();
    }
  });

  it.each(nested)("keeps fields inside each nested search boundary %#", ({ pane, shell, active, child }) => {
    const field = line("");
    const inner = document.createElement("section");
    if (shell) inner.dataset.shellId = "embedded";
    if (pane) inner.dataset.slot = "window";
    inner.dataset.active = String(active);
    inner.append(field.parentElement!.cloneNode(true));
    field.closest('[data-slot="window"]')!.prepend(inner);
    const nestedField = inner.querySelector("input")!;
    expect(isWindowSearchTypingTarget(nestedField)).toBe(child);
    expect(queryWindowSearchInput(true, nestedField)).toBe(child ? nestedField : null);
    expect(queryWindowSearchInput(true, field)).toBe(field);
  });

  it("returns from an empty search to the same viewport on Escape", async () => {
    const view = render(<div data-slot="window" data-active="true">
      <div data-slot="window" data-active="true"><div data-engagement-viewport="" tabIndex={0} /></div>
      <div data-engagement-viewport="" tabIndex={0} data-local="" />
      <Search active input={{ id: "search-input", onAbort: vi.fn() }} />
    </div>);
    const field = view.container.querySelector("input")!;
    field.focus();
    fireEvent.keyDown(field, { key: "Escape" });
    await Promise.resolve();
    expect(document.activeElement).toBe(view.container.querySelector("[data-local]"));
  });

  it.each(owners)("routes viewport keys for $target to $owner alone", ({ target, owner }) => {
    document.body.innerHTML = `
      <section data-shell-id="one"><div data-slot="window" data-active="true">
        <div data-editor-key-owner id="first"><canvas id="a"></canvas>
          <div data-editor-key-owner="disabled"><canvas id="paused"></canvas></div>
          <div data-shell-id="embedded"><canvas id="embedded"></canvas></div>
          <div role="dialog" id="dialog"></div><button id="button"></button><input id="slider" type="range">
          <div data-slot="window" data-active="true"><div data-editor-key-owner id="child"><canvas id="nested"></canvas></div></div>
        </div></div>
        <div data-slot="window" data-active="false"><div data-editor-key-owner id="off"><canvas id="inactive"></canvas></div></div>
      </section>
      <section data-shell-id="two"><div data-slot="window" data-active="true"><div data-editor-key-owner id="second"><canvas id="b"></canvas></div></div></section>
      <div id="outside"></div><div data-editor-key-owner id="single"><canvas id="standalone"></canvas></div>`;
    const origin = target === "body" ? document.body : document.getElementById(target);
    const matches = [...document.querySelectorAll<HTMLElement>("[data-editor-key-owner]")].filter(root => ownsEditorKeyTarget(root, origin));
    expect(matches.map(root => root.id)).toEqual(owner ? [owner] : []);
  });

  it.each(completions)("uses plain Tab only for an available suffix %#", ({ draft, result, handled, ...event }) => {
    const select = vi.fn(), submit = vi.fn();
    const view = render(<Search active input={{ id: "search-input", onSubmit: submit }} possibles={[{ id: "sphere", label: "Sphere", onSelect: select }]} />);
    const field = view.container.querySelector("input")!;
    fireEvent.change(field, { target: { value: draft } });
    expect(fireEvent.keyDown(field, event)).toBe(!handled);
    expect(field.value.toLowerCase()).toBe(result);
    expect(select).not.toHaveBeenCalled();
    expect(submit).not.toHaveBeenCalled();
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

describe("one active suggestion in each editor", () => {
  afterEach(cleanup);

  it.each(navigation.arrows)("announces and executes the same row after $key", async ({ key, selected }) => {
    const onSelect = vi.fn();
    const rows = navigation.rows.map(row => ({ ...row, onSelect: () => onSelect(row.id) }));
    const view = render(<Search active input={{ id: "shape" }} possibles={rows} />);
    const field = view.container.querySelector("input")!;
    fireEvent.click(view.container.querySelector('[data-slot="search-possibles-toggle"]')!);
    const list = await view.findByRole("listbox");
    fireEvent.keyDown(field, { key });
    const chosen = view.getByRole("option", { selected: true });
    expect(chosen.getAttribute("data-value")).toBe(selected);
    expect(field.getAttribute("aria-controls")).toBe(list.id);
    expect(field.getAttribute("aria-activedescendant")).toBe(chosen.id);
    expect(field.getAttribute("aria-expanded")).toBe("true");
    fireEvent.keyDown(field, { key: "Enter" });
    expect(onSelect.mock.calls).toEqual([[selected]]);
    expect(field.getAttribute("aria-expanded")).toBe("false");
    expect(field.hasAttribute("aria-activedescendant")).toBe(false);
  });

  it("keeps the active row visible within the list and reports a query without results", async () => {
    const view = render(<Search active input={{ id: "shape" }} possibles={navigation.rows} />);
    const field = view.container.querySelector("input")!;
    fireEvent.keyDown(field, { key: "ArrowDown", altKey: true });
    const list = await view.findByRole("listbox");
    const options = view.getAllByRole("option");
    list.style.overflowY = "auto";
    Object.defineProperties(list, {
      clientWidth: { value: 100 }, clientHeight: { value: 40 },
      scrollWidth: { value: 100 }, scrollHeight: { value: options.length * 30 },
    });
    list.getBoundingClientRect = () => new DOMRect(0, 40, 100, 40);
    options[1]!.getBoundingClientRect = () => new DOMRect(0, 70 - list.scrollTop, 100, 30);
    fireEvent.keyDown(field, { key: "ArrowDown" });
    expect(list.scrollTop).toBe(20);
    fireEvent.change(field, { target: { value: "zzz" } });
    expect(field.hasAttribute("aria-activedescendant")).toBe(false);
    expect(view.getByRole("status").textContent).toBeTruthy();
    fireEvent.keyDown(field, { key: "Escape" });
    expect(field.getAttribute("aria-expanded")).toBe("false");
  });

  it("retires the idle draft when a window starts and ends a tool", () => {
    const idle = <Search active input={{ id: "search-input" }} possibles={navigation.rows} />;
    const view = render(idle);
    const field = () => view.container.querySelector("input")!;
    fireEvent.change(field(), { target: { value: navigation.draft } });
    view.rerender(<Search active sessionActive input={{ id: "search-input", value: "", onChange: vi.fn() }} />);
    fireEvent.change(field(), { target: { value: navigation.typed } });
    view.rerender(idle);
    expect(field().value).toBe("");
  });

  it("keeps a chosen identity when the available tools reorder", () => {
    const selected = vi.fn();
    const rows = navigation.rows.map(row => ({ ...row, label: "Line", onSelect: () => selected(row.id) }));
    const view = render(<Search active input={{ id: "draw" }} possibles={rows} />);
    const field = view.container.querySelector("input")!;
    fireEvent.change(field, { target: { value: navigation.draft } });
    fireEvent.keyDown(field, { key: "ArrowDown" });
    view.rerender(<Search active input={{ id: "draw" }} possibles={[rows[1]!, rows[0]!, rows[2]!]} />);
    fireEvent.keyDown(field, { key: "Enter" });
    expect(selected.mock.calls).toEqual([[navigation.arrows[0]!.selected]]);
  });
});

describe("concurrent editor search lines", () => {
  afterEach(() => { document.body.innerHTML = ""; });

  function pair() {
    const peer = line(ownership.peer);
    const root = peer.closest("div[data-slot=window]")!.cloneNode(true) as HTMLElement;
    document.body.append(root);
    const field = root.querySelector("input")!;
    field.value = ownership.owner;
    const target = root.querySelector<HTMLElement>("[data-engagement-viewport]")!;
    target.focus();
    const writes: string[] = [];
    for (const input of [field, peer]) input.addEventListener("ui-search-line-draft", (event) => {
      writes.push((event.target === field ? "owner:" : "peer:") + (event as CustomEvent).detail.text);
    }, { once: true });
    return { peer, root, field, target, writes, ...spec() };
  }

  it("uses the focused editor for confirmation", () => {
    const { field, target, search, taken } = pair();
    field.focus();
    routeEngagementKey(search, press("Enter", target));
    expect(taken.submit.mock.calls).toEqual([[ownership.owner]]);
  });

  it("routes Space using only the local draft", () => {
    const { target, taken } = pair();
    routeWindowSearchSpace({ input: { id: "local", onSubmit: taken.submit } }, press(" ", target));
    expect(taken.submit.mock.calls).toEqual([[ownership.owner]]);
  });

  it("types into the owning line", () => {
    const { target, search, writes } = pair();
    routeWindowSearchKeydown(search, press(ownership.key, target));
    expect(writes).toEqual(["owner:"+ownership.appended]);
  });

  it("clears only the owning line", () => {
    const { target, search, writes } = pair();
    routeWindowSearchEscape(search, press("Escape", target), { chromeVisible: true, actionActive: true });
    expect(writes).toEqual(["owner:"]);
  });

  it("keeps a folded editor draft out of its peer", () => {
    const { target, field, search, writes, taken } = pair();
    field.remove();
    routeWindowSearchKeydown(search, press(ownership.key, target));
    expect(writes).toEqual([]);
    expect(taken.change.mock.calls).toEqual([[ownership.folded]]);
  });

  it("never redirects deferred focus from an inactive owner to its peer", () => {
    const { root, target } = pair();
    root.removeAttribute("data-active");
    expect(focusActiveSearchInput(root)).toBe(false);
    expect(document.activeElement).toBe(target);
  });

  it("focuses only the current editor and declines an ambiguous lookup", () => {
    const { field } = pair();
    expect(focusActiveSearchInput()).toBe(true);
    expect(document.activeElement).toBe(field);
    field.blur();
    expect(queryWindowSearchInput()).toBeNull();
  });
});

describe("shared keyboard confirmation", () => {
  afterEach(cleanup);

  it("preserves app command names beside compact tool names", async () => {
    const view = render(<Search active input={{ id: "labels" }} possibles={confirmation.rows} />);
    fireEvent.keyDown(view.container.querySelector("input")!, { key: "ArrowDown", altKey: true });
    const options = await view.findAllByRole("option");
    const order = [...confirmation.rows.keys()].sort((a, b) => Number(!!confirmation.rows[a]!.command) - Number(!!confirmation.rows[b]!.command));
    expect(options.map(row => row.textContent)).toEqual(order.map(i => confirmation.labels[i]));
  });

  it.each(confirmation.filters)("ranks command and tool results for $draft", ({ draft, order }) => {
    expect(filterSearchPossibles(draft, confirmation.rows).map(row => row.id)).toEqual(order.map(i => confirmation.rows[i]!.id));
  });

  it.each(confirmation.cases)("confirms only the intended result for $draft and $order", test => {
    const matches = test.order.map(i => confirmation.rows[i]!);
    const chosen = test.query === test.draft ? matches.findIndex(row => row.id === test.choice) : -1;
    const active = Math.max(0, chosen);
    expect(active).toBe(test.active);
    expect(searchConfirmedRow(test.draft, matches, active, chosen >= 0)?.id ?? null).toBe(test.enter);
    expect(searchConfirmedRow(test.draft, matches, active, chosen >= 0, test.open ? "confirm" : "closed-space")?.id ?? null).toBe(test.space);
  });

  it("keeps a space in a multiword command even with a similar tool in the results", () => {
    const selected = vi.fn();
    const rows = confirmation.rows.slice(2, 4).map(row => ({ ...row, onSelect: () => selected(row.id) }));
    const view = render(<Search active input={{ id: "search" }} possibles={rows} />);
    const field = view.container.querySelector("input")!;
    fireEvent.change(field, { target: { value: "Line" } });
    expect(fireEvent.keyDown(field, { key: " " })).toBe(true);
    expect(selected).not.toHaveBeenCalled();
    fireEvent.keyDown(field, { key: "Enter" });
    expect(selected.mock.calls).toEqual([["command.line"]]);
  });
});

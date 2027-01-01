/** 🪟️ Routing across two shell roots, a nested editor and an unrelated field. */
import { expect, test } from "bun:test";
import { useRef, type KeyboardEvent as ReactKeyboardEvent, type ReactNode } from "react";
import { act, fireEvent, render, waitFor } from "@testing-library/react";
import { activeShellRoot, registerShellActivityRoot, useShellKeydown } from "@semio-tech/ui-react";
import { useShellHeldControlsV1 } from "../../🏛️ShellHost/🚦️held-controls/🟦️.ts";
import { inputBarrierForRootV1, type InputBarrierV1 } from "../🟦️.ts";
import cases from "./shells.json";
import covers from "./covers.json";
import canvasKeys from "./canvas-keys.json";
import { createDocumentSwitchesV1, createOpeningStateV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import { DocumentSwitchCoverV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.tsx";

test("each root stays active until its last subscriber leaves", () => {
  const root = document.createElement("section");
  const one = registerShellActivityRoot(root);
  const two = registerShellActivityRoot(root);
  try {
    one();
    one();
    expect(activeShellRoot()).toBe(root);
  } finally { two(); }
});

for (const row of cases) test(row.name, () => {
  const keys: string[] = [];
  function Editor({ id, children }: { id: string; children?: ReactNode }) {
    const root = useRef<HTMLDivElement>(null);
    useShellKeydown(root, () => keys.push(id));
    return <div ref={root} data-shell-id={id}><button id={id} />{children}</div>;
  }
  const view = render(<><Editor id="first"><Editor id="inner" /></Editor><Editor id="second" /><input id="outside" /></>);
  try {
    document.getElementById(row.focus)!.focus();
    fireEvent.keyDown(row.target === "body" ? document.body : document.getElementById(row.target)!, { key: "x" });
    expect(keys).toEqual(row.expected);
  } finally { view.unmount(); }
});

test("a pending tool holds its own controls while another shell stays interactive", async () => {
  const clicks: string[] = [];
  const barriers = new Map<string, InputBarrierV1>();
  function Editor({ id }: { id: string }) {
    const root = useRef<HTMLDivElement>(null);
    barriers.set(id, inputBarrierForRootV1(root));
    useShellHeldControlsV1(root, "en", () => {});
    return <div ref={root} data-shell-id={id}><button id={id} onClick={() => clicks.push(id)} /></div>;
  }
  const view = render(<><Editor id="left" /><Editor id="right" /></>);
  let finish!: () => void;
  const command = new Promise<void>(resolve => { finish = resolve; });
  try {
    barriers.get("left")!.track("setActiveTool", "user", command);
    fireEvent.click(document.getElementById("left")!);
    fireEvent.click(document.getElementById("right")!);
    expect(clicks).toEqual(["right"]);
    await act(async () => { finish(); await command; });
    await waitFor(() => expect(clicks).toEqual(["right", "left"]));
  } finally { finish(); view.unmount(); }
});

for (const row of covers) test(row.name, async () => {
  const opening = createOpeningStateV1();
  const switches = createDocumentSwitchesV1();
  const view = render(<>
    <div data-shell-id="one">
      <button id="own" />
      <DocumentSwitchCoverV1 locale="de" opening={opening} switches={switches} />
    </div>
    <div data-shell-id="two"><button id="other" /></div>
  </>);
  const own = document.getElementById("own")!;
  const other = document.getElementById("other")!;
  const release = [own, other].map(button => registerShellActivityRoot(button.parentElement!));
  try {
    document.getElementById(row.initial)!.focus();
    await act(async () => opening.begin());
    const cancel = view.container.querySelector("[data-semio-document-switch-cancel]")!;
    expect(document.activeElement === (row.focus === "cancel" ? cancel : other)).toBe(true);
    expect(own.inert).toBe(true);
    expect(Boolean(other.inert)).toBe(false);
    expect(fireEvent.keyDown(document.activeElement!, { key: "Escape" })).toBe(!row.cancel);
    expect(opening.active()).toBe(!row.cancel);
    await act(async () => opening.end());
    expect(document.activeElement === document.getElementById(row.initial)).toBe(true);
    expect(own.inert).toBe(false);
  } finally { release.forEach(dispose => dispose()); view.unmount(); }
});

test("a key typed into the chrome around a covered editor reaches it and cancels nothing", async () => {
  const opening = createOpeningStateV1(), switches = createDocumentSwitchesV1();
  const view = render(<div data-shell-id="one">
    <input id="chrome" />
    <div><button id="own" /><DocumentSwitchCoverV1 locale="de" opening={opening} switches={switches} /></div>
  </div>);
  const chrome = document.getElementById("chrome")!;
  const release = registerShellActivityRoot(chrome.parentElement!);
  try {
    await act(async () => opening.begin());
    chrome.focus();
    expect([fireEvent.keyDown(chrome, { key: "x" }), fireEvent.keyDown(chrome, { key: "Escape" }), opening.active()]).toEqual([true, true, true]);
    expect(fireEvent.keyDown(document.getElementById("own")!, { key: "x" })).toBe(false);
  } finally { release(); view.unmount(); }
});

test("document opening gives the progress and cancellation controls one shared frame", () => {
  const opening = createOpeningStateV1();
  const switches = createDocumentSwitchesV1();
  const task = switches.begin("Zürich");
  const view = render(<DocumentSwitchCoverV1 locale="de" opening={opening} switches={switches} />);
  try {
    const progress = view.getByRole("progressbar");
    const button = view.getByRole("button", { name: "Öffnen abbrechen" });
    expect(progress.getAttribute("aria-label")).toBe(view.getByRole("status").textContent);
    expect(button.closest("[data-shared-border-cells][data-shared-border-frame]")?.contains(progress)).toBe(true);
    fireEvent.click(button);
    expect(task.signal.aborted).toBe(true);
  } finally { view.unmount(); task.end(); }
});

test("a rejected key releases only its own queue and reports the active locale", async () => {
  const notices: string[] = [];
  const clicks: string[] = [];
  const root = { current: null as HTMLDivElement | null };
  function Editor() {
    useShellHeldControlsV1(root, "DE_ch", text => { notices.push(text); });
    return <div ref={root}><button onClick={() => clicks.push("used")}>OK</button></div>;
  }
  const view = render(<Editor />);
  try {
    const button = view.getByRole("button");
    const result = Promise.resolve({kind:"refused",reason:"not-ready"});
    inputBarrierForRootV1(root).track("setActiveUtility", "user", result);
    fireEvent.click(button);
    await act(async () => { await result; });
    await waitFor(() => expect(notices).toHaveLength(1));
    expect(notices[0]).toContain("fehlgeschlagen");
    expect(clicks).toEqual([]);
    fireEvent.click(button);
    expect(clicks).toEqual(["used"]);
  } finally { view.unmount(); }
});

for (const row of canvasKeys) test(row.name, async () => {
  const keys: string[] = [];
  const root = { current: null as HTMLDivElement | null };
  function Editor() {
    useShellHeldControlsV1(root, "en", () => {});
    const record = (event: ReactKeyboardEvent) => {
      keys.push([event.type, event.key, ...(event.shiftKey ? ["Shift"] : []),
        ...(event.altKey ? ["Alt"] : []), ...(event.repeat ? ["repeat"] : [])].join(":"));
    };
    return <div ref={root} onKeyDown={record} onKeyUp={record}>
      <div id="drawing" data-drawing-surface="" tabIndex={0} role="group" />
      <input id="text" />
    </div>;
  }
  const view = render(<Editor />);
  let complete!: () => void;
  let publish!: () => void;
  const command = new Promise<void>(resolve => { complete = resolve; });
  const published = new Promise<void>(resolve => { publish = resolve; });
  const target = document.getElementById(row.target)!;
  const barrier = inputBarrierForRootV1(root);
  const detach = barrier.publishedBy(() => published);
  try {
    target.focus();
    if (!row.idle) barrier.track("setActiveUtility", "user", command);
    for (const { type, ...event } of row.events) {
      fireEvent[type === "keydown" ? "keyDown" : "keyUp"](target, { code: event.key, ...event });
    }
    expect(keys).toEqual(row.during);
    if (row.moveFocus) document.getElementById("text")!.focus();
    await act(async () => { complete(); await command; });
    expect(keys).toEqual(row.during);
    await act(async () => { publish(); await published; });
    await waitFor(() => expect(keys).toEqual(row.after));
  } finally { complete(); publish(); detach(); view.unmount(); }
});

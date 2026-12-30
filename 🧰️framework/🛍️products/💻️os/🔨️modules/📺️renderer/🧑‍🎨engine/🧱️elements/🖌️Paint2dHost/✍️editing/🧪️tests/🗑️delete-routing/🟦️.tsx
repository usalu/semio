// @vitest-environment jsdom
/** 🗑️ The image editor yields Delete to the app command that owns selection and layer semantics. */
import { readFileSync } from "node:fs";
import userEvent from "@testing-library/user-event";
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createShellScope, ShellScopeProvider, useShellKeydown } from "@semio-tech/ui-react";
import { createRef } from "react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { afterEach, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import { appShortcutBlockedByFocusV1, matchAppShortcutV1 } from "../../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import cases from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

for (const row of cases) it(`routes ${row.key} to Raster with selectedPixels=${row.selectedPixels}`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const source = readFileSync("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🦀️.rs", "utf8");
  const keys = /\.keybinding\("([^"]+)", "deleteSelection"\)/u.exec(source)?.[1];
  expect(keys).toBe("delete,backspace");
  const root = createRef<HTMLDivElement>(), host = createRef<HTMLDivElement>();
  const action = vi.fn(), dispatch = vi.fn();
  const bindings = [{ keys: keys!, action: { action: "deleteSelection" } }];
  function ShellKeys() {
    useShellKeydown(root, event => {
      if (event.defaultPrevented || appShortcutBlockedByFocusV1(event)) return;
      const match = matchAppShortcutV1(bindings, event, new Set(), [], () => true);
      if (match) { event.preventDefault(); action(match.binding.action.action); }
    });
    return null;
  }
  const selected = row.selectedPixels ? JSON.stringify({ layerId: "p", target: "pixels", width: 4, height: 4, spans: [{ start: 0, length: 1, coverage: 255 }] }) : undefined;
  const view = render(<div ref={root}><ShellKeys /><div ref={host}><PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: "p", width: 4, height: 4 }] })} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} pixelSelectionJson={selected} activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255} camera={{ current: { x: 0, y: 0, zoom: 1 } }} container={host} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} /></div></div>);
  const editor = view.getByRole("application", { name: "Image editor" });
  editor.focus();
  expect(document.activeElement).toBe(editor);
  await userEvent.setup().keyboard(`{${row.key}}`);
  expect(action).toHaveBeenCalledExactlyOnceWith("deleteSelection");
  expect(dispatch).not.toHaveBeenCalled();
});


it("does not delete against a pending selection", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const root = createRef<HTMLDivElement>(), host = createRef<HTMLDivElement>();
  let finish!: () => void;
  const pending = new Promise<void>(resolve => { finish = resolve; });
  const dispatch = vi.fn(() => pending), action = vi.fn();
  function ShellKeys() {
    useShellKeydown(root, event => { if (!event.defaultPrevented && event.key === "Delete") { event.preventDefault(); action(); } });
    return null;
  }
  const view = render(<div ref={root}><ShellKeys /><div ref={host}><PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: "p", width: 4, height: 4 }] })} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255} camera={{ current: { x: 0, y: 0, zoom: 1 } }} container={host} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} /></div></div>);
  const editor = view.getByRole("application", { name: "Image editor" });
  editor.focus();
  const user = userEvent.setup();
  await user.keyboard("{Control>}a{/Control}");
  expect(dispatch).toHaveBeenCalledWith("selectPixels", expect.anything(), expect.anything());
  await user.keyboard("{Delete}");
  expect(action).not.toHaveBeenCalled();
  expect(view.getByText("The last change is still being applied. Try again in a moment.")).toBeTruthy();
  await act(async () => { finish(); await pending; });
  await waitFor(() => expect(view.container.querySelector("[role=progressbar]")).toBeNull());
  await user.keyboard("{Delete}");
  expect(action).toHaveBeenCalledOnce();
  expect(view.container.textContent).not.toContain("The last change is still being applied. Try again in a moment.");
});


for (const withRoot of [false, true]) it(`does not delete before a held stroke and its commit finish (root=${withRoot})`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const root = createRef<HTMLDivElement>(), host = createRef<HTMLDivElement>();
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  let finish!: () => void;
  const pending = new Promise<void>(resolve => { finish = resolve; });
  const dispatch = vi.fn(() => pending), action = vi.fn();
  function ShellKeys() {
    useShellKeydown(root, event => { if (!event.defaultPrevented && event.key === "Delete") { event.preventDefault(); action(); } });
    return null;
  }
  const overlay = <div ref={root}><ShellKeys /><div ref={host}><PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: "p", width: 4, height: 4 }] })} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility="paintBrush" brushSize={1} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255} camera={{ current: { x: 0, y: 0, zoom: 1 } }} container={host} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} /></div></div>;
  const view = render(withRoot ? <ShellScopeProvider scope={scope}>{overlay}</ShellScopeProvider> : overlay);
  host.current!.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 } as DOMRect);
  const editor = view.getByRole("application", { name: "Image editor" });
  editor.setPointerCapture = () => {}; editor.releasePointerCapture = () => {}; editor.hasPointerCapture = () => true;
  fireEvent.pointerDown(editor, { pointerId: 1, button: 0, clientX: 50, clientY: 50 });
  fireEvent.keyDown(editor, { key: "Delete" });
  expect(action).not.toHaveBeenCalled();
  fireEvent.pointerUp(editor, { pointerId: 1, button: 0, clientX: 51, clientY: 51 });
  expect(dispatch).toHaveBeenCalledWith("paintStroke", expect.anything(), expect.anything());
  fireEvent.keyDown(editor, { key: "Delete" });
  expect(action).not.toHaveBeenCalled();
  await act(async () => { finish(); await pending; });
  await waitFor(() => expect(view.container.querySelector("[role=progressbar]")).toBeNull());
  fireEvent.keyDown(editor, { key: "Delete" });
  expect(action).toHaveBeenCalledOnce();
});

it("leaves Backspace to a focused text input", async () => {
  const root = createRef<HTMLDivElement>(), action = vi.fn();
  function ShellKeys() {
    useShellKeydown(root, event => { if (!event.defaultPrevented && !appShortcutBlockedByFocusV1(event) && event.key === "Backspace") { event.preventDefault(); action(); } });
    return null;
  }
  const view = render(<div ref={root}><ShellKeys /><input aria-label="Layer name" defaultValue="abc" /></div>);
  const field = view.getByRole("textbox", { name: "Layer name" }) as HTMLInputElement;
  field.focus(); field.setSelectionRange(3, 3);
  await userEvent.setup().keyboard("{Backspace}");
  expect(field.value).toBe("ab");
  expect(action).not.toHaveBeenCalled();
});

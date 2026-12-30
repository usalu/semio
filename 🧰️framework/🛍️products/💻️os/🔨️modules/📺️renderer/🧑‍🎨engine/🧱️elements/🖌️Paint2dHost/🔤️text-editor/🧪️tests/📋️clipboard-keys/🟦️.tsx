// @vitest-environment jsdom
/** 📋️ Clipboard chords stay native in the text editor and reach the app shortcut boundary on the image surface. */
import { cleanup, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dTextEditor } from "../../🟦️.tsx";
import { PixelEditingOverlay } from "../../../✍️editing/🟦️.tsx";
import { appShortcutBlockedByFocusV1, matchAppShortcutV1 } from "../../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { routeAppKeybindingV1 } from "../../../../🏛️ShellHost/⌨️window-scope/🟦️.ts";
import cases from "./🔣️.json";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

for (const entry of cases) it(`keeps ${entry.modifier}+${entry.key} native in text and routes it from the image`, () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const surface = createRef<HTMLDivElement>();
  const camera = createRef<{ x: number; y: number; zoom: number }>();
  camera.current = { x: 0, y: 0, zoom: 1 };
  const published = { id: "text", value: "hello", transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, closing: false, lines: [], actions: { input: "", commit: "commitTextEdit", cancel: "cancelTextEdit" } };
  const view = render(<div ref={surface}><PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: "layer", width: 10, height: 10 }] })} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["layer"])} activeUtility="brush" brushSize={1} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255} camera={camera} container={surface} onWheel={() => {}} onCameraChange={() => {}} dispatch={() => {}} /><Paint2dTextEditor published={published} camera={camera.current} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={() => {}} /></div>);
  const field = view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-editor]")!;
  const canvas = view.container.querySelector<HTMLElement>("[role=application]")!;
  expect(field).toBeTruthy();
  expect(canvas).toBeTruthy();
  const bindings = [{ keys: "mod+c", action: { action: "copy" } }, { keys: "mod+v", action: { action: "paste" } }];
  const routed: string[] = [];
  const ownership: boolean[] = [];
  const capture = (event: KeyboardEvent) => ownership.push(appShortcutBlockedByFocusV1(event));
  const listener = (event: KeyboardEvent) => {
    if (event.defaultPrevented || appShortcutBlockedByFocusV1(event)) return;
    const match = matchAppShortcutV1(bindings, event, new Set(), [], () => true);
    if (match && routeAppKeybindingV1({ kinds: [], mounted: [], focusedWindowId: null, actionId: match.binding.action.action, editableFocused: appShortcutBlockedByFocusV1(event), isCommand: true }).kind === "command") { event.preventDefault(); routed.push(match.binding.action.action); }
  };
  window.addEventListener("keydown", capture, true);
  window.addEventListener("keydown", listener);
  try {
      field.focus();
      expect(document.activeElement).toBe(field);
      const textEvent = new KeyboardEvent("keydown", { key: entry.key, [entry.modifier]: true, bubbles: true, cancelable: true });
      expect(field.dispatchEvent(textEvent)).toBe(true);
      expect(textEvent.defaultPrevented).toBe(false);
      expect(routed).toEqual([]);
      expect(ownership).toEqual([true]);
      canvas.focus();
      expect(document.activeElement).toBe(canvas);
      const canvasEvent = new KeyboardEvent("keydown", { key: entry.key, [entry.modifier]: true, bubbles: true, cancelable: true });
      expect(canvas.dispatchEvent(canvasEvent)).toBe(false);
      expect(routed.splice(0)).toEqual([entry.action]);
      expect(ownership).toEqual([true, false]);
  } finally { window.removeEventListener("keydown", listener); window.removeEventListener("keydown", capture, true); }
});

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { InkTableCellEditorOverlay, InkTextEditorOverlay } from "../../🧱️elements/🖋️InkCanvasHost/🪟️ink-overlays/🟦️.tsx";
import { HostActivity } from "../../🧱️elements/⏳️HostActivity/🟦️.tsx";
import cases from "./controls.json";

const base = { ...cases.bounds, id: "note", name: "Note", locked: false, visible: true };
const text = { ...base, kind: "text", fontWeight: "normal", align: "left", fontSize: 14, paragraphs: [{ runs: [{ text: "Title" }] }] } as const;
const table = { ...base, kind: "table", columns: ["A"], rows: [[{ content: "Title" }]] } as const;

afterEach(cleanup);

describe("editor controls", () => {
  it.each(["en", "de"] as const)("keeps focus transfers inside one formatting session (%s)", (language) => {
    const i18n = createShellI18nInstance(language);
    const onCommit = vi.fn(), onCancel = vi.fn();
    const view = render(<UiI18nProvider instance={i18n}><InkTextEditorOverlay block={text} screenBounds={cases.bounds} onCommit={onCommit} onCancel={onCancel} /></UiI18nProvider>);
    const controls = cases.format.map(row => view.getByRole("button", { name: row[language] }));
    const editor = view.getByRole("textbox");
    expect(editor).toBe(document.activeElement);
    controls[3]!.focus();
    fireEvent.click(controls[3]!);
    const url = view.container.querySelector("input[type=url]")!;
    expect(document.activeElement).toBe(url);
    fireEvent.keyDown(url, { key: "Escape" });
    expect(document.activeElement).toBe(editor);
    expect(onCancel).not.toHaveBeenCalled();
    controls[0]!.focus();
    expect(onCommit).not.toHaveBeenCalled();
    fireEvent.keyDown(controls[0]!, { key: "Escape" });
    fireEvent.blur(controls[0]!);
    expect(onCancel).toHaveBeenCalledTimes(1);
    expect(onCommit).not.toHaveBeenCalled();
    cleanup();
    disposeShellI18nInstance(i18n);
  });

  it.each(cases.finish)("finishes a cell once on $key followed by blur", ({ key, cancel, commit }) => {
    const onCommit = vi.fn(), onCancel = vi.fn();
    const props = { block: table, row: 0, col: 0, screenBounds: cases.bounds, onCommit, onCancel };
    const i18n = createShellI18nInstance("en");
    const view = render(<UiI18nProvider instance={i18n}><InkTableCellEditorOverlay {...props} /><InkTableCellEditorOverlay {...props} /></UiI18nProvider>);
    const inputs = view.container.querySelectorAll("input");
    expect(inputs).toHaveLength(2);
    expect(inputs[0]!.id).not.toEqual(inputs[1]!.id);
    onCommit.mockClear();
    fireEvent.keyDown(inputs[1]!, { key });
    fireEvent.blur(inputs[1]!);
    expect(onCancel).toHaveBeenCalledTimes(cancel);
    expect(onCommit).toHaveBeenCalledTimes(commit);
    cleanup();
    disposeShellI18nInstance(i18n);
  });

  it("keeps activity, progress and cancellation in one frame", () => {
    const { status, progress, action } = cases.activity;
    const run = vi.fn();
    const view = render(<HostActivity message={status} progress={{ ...progress, label: status }} action={{ label: action, run }} />);
    const frame = view.getByRole("status").closest("[data-shared-border-frame]");
    expect(frame).not.toBeNull();
    expect(frame?.contains(view.getByRole("progressbar"))).toBe(true);
    fireEvent.click(view.getByRole("button", { name: action }));
    expect(run).toHaveBeenCalledOnce();
  });
});

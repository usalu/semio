import surfaceRows from "../../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { shellReportNoticeV1, TransientNotice, type TransientNoticeViewV1 } from "../🟦️.tsx";
import { SHELL_TRANSIENT_ALERT_AUTO_DISMISS_MS, SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS, TRANSIENT_NOTICE_TONE_CLASS } from "../../🎚️shell-model/🟦️.tsx";

const refusals = { en: "Animated PNG files are not supported. Choose a still PNG.", de: "Animierte PNG-Dateien werden nicht unterstützt. Eine Einzelbild-PNG-Datei wählen." } as const;
const closeLabels = { en: "Close", de: "Schließen" } as const;

describe("🍞️ TransientNotice accessibility", () => {
  afterEach(cleanup);

  for (const locale of ["en", "de"] as const) {
    it(`announces the animated PNG refusal as an assertive alert named by its ${locale} text`, () => {
      const view = render(<TransientNotice notice={{ id: 1, message: refusals[locale], kind: "error", code: "raster.import.animated-png" }} closeLabel={closeLabels[locale]} onClose={() => {}} />);
      const alert = view.getByRole("alert");
      expect(alert.getAttribute("aria-live")).toBe("assertive");
      expect(alert.getAttribute("data-notice-code")).toBe("raster.import.animated-png");
      expect(alert.textContent).toContain(refusals[locale]);
      expect(view.getByRole("button", { name: `${closeLabels[locale]}: ${refusals[locale]}` })).toBeTruthy();
    });
  }

  it("keeps non-urgent notices polite", () => {
    const view = render(<TransientNotice notice={{ id: 2, message: "Saved", kind: "info" }} closeLabel="Close" onClose={() => {}} />);
    expect(view.getByRole("status").getAttribute("aria-live")).toBe("polite");
  });

  it("reads on the popover colour in every tone, stands below the navigation bar, and keeps a refusal longer than a remark", () => {
    for (const [kind, tone] of Object.entries(TRANSIENT_NOTICE_TONE_CLASS)) {
      expect(tone, kind).toContain("bg-popover");
    }
    const view = render(<TransientNotice notice={{ id: 3, message: "Refused", kind: "error" }} closeLabel="Close" onClose={() => {}} />);
    expect(view.getByRole("alert").className).toContain(surfaceRows.notice.anchor);
    expect(SHELL_TRANSIENT_ALERT_AUTO_DISMISS_MS).toBeGreaterThan(SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS);
  });

  it("states how many notes a report of several lines carries and lists them on demand, in both languages", () => {
    expect(shellReportNoticeV1("model.ifc", "en")).toBeNull();
    expect(shellReportNoticeV1("model.ifc\n", "en")).toBeNull();
    expect(shellReportNoticeV1("model.ifc\nwall w1: no layer", "de")?.message).toBe("model.ifc: 1 Hinweis");
    const report = shellReportNoticeV1("model.xml\nsurface s1: no U-value\nspace r1: no storey", "en")!;
    expect(report.message).toBe("model.xml: 2 notes");
    expect(shellReportNoticeV1("model.xml\nfirst\n+40", "de")).toEqual({ message: "model.xml: 41 Hinweise", details: { label: "Liste anzeigen", items: ["first", "und 40 weitere"] } });
    const view = render(<TransientNotice notice={{ id: 4, kind: "warning", ...report }} closeLabel="Close" onClose={() => {}} />);
    expect(view.getByText("Show list").tagName).toBe("SUMMARY");
    expect([...view.container.querySelectorAll("li")].map((item) => item.textContent)).toEqual(["surface s1: no U-value", "space r1: no storey"]);
  });
});

/** ⏸️ WCAG 2.2.1: a notice being read stays. It is timed by its own view, which pauses under the pointer and under focus. */
describe("🍞️ TransientNotice timing", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => { cleanup(); vi.useRealTimers(); });
  const wait = (ms: number) => act(() => { vi.advanceTimersByTime(ms); });
  const mount = (notice: Partial<TransientNoticeViewV1> = {}) => {
    const closed = vi.fn();
    const view = render(<><button type="button">before</button><TransientNotice notice={{ id: 9, message: "Saved", kind: "info", ...notice }} closeLabel="Close" onClose={closed} /></>);
    return { closed, view, notice: () => view.getByRole("status"), close: () => view.getByRole("button", { name: /^Close/u }) };
  };

  it("closes a remark after its time and a warning only after the longer one", () => {
    const remark = mount();
    wait(SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS);
    expect(remark.closed).toHaveBeenCalledTimes(1);
    cleanup();
    const warned = vi.fn();
    render(<TransientNotice notice={{ id: 10, message: "Refused", kind: "warning" }} closeLabel="Close" onClose={warned} />);
    wait(SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS);
    expect(warned).not.toHaveBeenCalled();
    wait(SHELL_TRANSIENT_ALERT_AUTO_DISMISS_MS);
    expect(warned).toHaveBeenCalledTimes(1);
  });

  it("keeps the notice of work in progress until the work withdraws it", () => {
    const shown = mount({ held: true });
    wait(SHELL_TRANSIENT_ALERT_AUTO_DISMISS_MS * 30);
    expect(shown.closed).not.toHaveBeenCalled();
  });

  for (const [name, hold, release] of [
    ["the pointer rests on it", (node: HTMLElement) => fireEvent.pointerEnter(node), (node: HTMLElement) => fireEvent.pointerLeave(node)],
    ["focus is inside it", (node: HTMLElement) => act(() => node.querySelector("button")!.focus()), (node: HTMLElement) => act(() => node.querySelector("button")!.blur())],
  ] as const) {
    it(`stays while ${name}, then runs its time again`, () => {
      const shown = mount();
      hold(shown.notice());
      wait(SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS * 3);
      expect(shown.closed).not.toHaveBeenCalled();
      release(shown.notice());
      wait(SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS);
      expect(shown.closed).toHaveBeenCalledTimes(1);
    });
  }

  it("keeps a notice with an action or a report until it is closed", () => {
    const shown = mount({ details: { label: "Show list", items: ["one"] } });
    wait(SHELL_TRANSIENT_ALERT_AUTO_DISMISS_MS * 3);
    expect(shown.closed).not.toHaveBeenCalled();
  });

  it("gives focus back to where it came from when it is closed from the keyboard", () => {
    const shown = mount();
    const before = shown.view.getByRole("button", { name: "before" });
    act(() => before.focus());
    act(() => shown.close().focus());
    fireEvent.click(shown.close());
    expect(document.activeElement).toBe(before);
  });
});

import { act, render } from "@semio-tech/ui-react/test";
import { expect, it, vi } from "vitest";
import { PaintFeedback } from "../../🚦️render-feedback/🟦️.tsx";
import fixture from "../🧫️fixtures/render-feedback.json" with { type: "json" };

it.each(fixture.locales)("keeps $language paint progress and controls inside one surface", ({ language, rendering, cancel, switching, failed }) => {
  const onCancel = vi.fn();
  const onScenePointer = vi.fn();
  const view = render(<div onPointerDown={onScenePointer}><PaintFeedback language={language} switching progress={fixture.progress} onCancel={onCancel} /></div>);
  try {
    expect(view.getByRole("progressbar", { name: rendering }).getAttribute("value")).toBe("2");
    expect(view.getByText(switching)).toBeTruthy();
    const button = view.getByRole("button", { name: cancel });
    button.focus();
    button.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(button.closest("[data-surface-control]")).toBeTruthy();
    expect(document.activeElement).toBe(button);
    expect(onScenePointer).not.toHaveBeenCalled();
    act(() => button.click());
    expect(onCancel).toHaveBeenCalledTimes(1);
    view.rerender(<PaintFeedback language={language} switching={false} failure={fixture.failure} progress={{ ...fixture.error, pending: true }} onCancel={onCancel} />);
    expect(view.queryByRole("button", { name: cancel })).toBeNull();
    expect(view.getByRole("alert").textContent).toContain(fixture.failure);
    expect(view.getByRole("alert").textContent).toContain(failed);
    expect(view.getByRole("alert").textContent).toContain(fixture.error.error);
  } finally { view.unmount(); }
});

it("shows caller-provided faults without choosing a language for paint status", () => {
  const view = render(<PaintFeedback language={fixture.unsupported} switching failure={fixture.failure} progress={fixture.progress} onCancel={() => {}} />);
  try {
    expect(view.getByRole("alert").textContent).toBe(fixture.failure);
    expect(view.queryByRole("progressbar")).toBeNull();
  } finally { view.unmount(); }
});

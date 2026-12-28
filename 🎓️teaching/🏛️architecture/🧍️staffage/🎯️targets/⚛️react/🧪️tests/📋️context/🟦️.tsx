import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ContextActions, clampMenu } from "../../🔨️modules/🪟️chrome/📋️context/🟦️.tsx";
afterEach(cleanup);
describe("context actions", () => {
  it("clamps to narrow viewports", () => {
    expect(clampMenu({ x: 310, y: 190 }, { width: 120, height: 100 }, { width: 320, height: 200 })).toEqual({ x: 196, y: 96 });
    expect(clampMenu({ x: -5, y: -1 }, { width: 500, height: 500 }, { width: 320, height: 200 })).toEqual({ x: 4, y: 4 });
  });
  it("navigates and dismisses", () => {
    const close = vi.fn();
    render(<ContextActions label="Actions" anchor={{ x: 20, y: 30 }} actions={[{ label: "First", run: vi.fn() }, { label: "Second", run: vi.fn() }]} close={close} />);
    expect(document.activeElement).toBe(screen.getByText("First"));
    fireEvent.keyDown(screen.getByRole("menu"), { key: "End" });
    expect(document.activeElement).toBe(screen.getByText("Second"));
    fireEvent.keyDown(screen.getByRole("menu"), { key: "ArrowDown" });
    expect(document.activeElement).toBe(screen.getByText("First"));
    fireEvent.pointerDown(document.body);
    expect(close).toHaveBeenCalledWith(false);
  });
  it("positions the rendered menu inside a narrow viewport and restores focus on Escape", () => {
    const close = vi.fn();
    const rect = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 120, bottom: 100, width: 120, height: 100, toJSON: () => ({}) });
    const width = window.innerWidth, height = window.innerHeight;
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 320 });
    Object.defineProperty(window, "innerHeight", { configurable: true, value: 200 });
    render(<ContextActions label="Actions" anchor={{ x: 310, y: 190 }} actions={[{ label: "First", run: vi.fn() }]} close={close} />);
    expect(screen.getByRole("menu").style.left).toBe("196px");
    expect(screen.getByRole("menu").style.top).toBe("96px");
    fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
    expect(close).toHaveBeenCalledWith(true);
    rect.mockRestore();
    Object.defineProperty(window, "innerWidth", { configurable: true, value: width });
    Object.defineProperty(window, "innerHeight", { configurable: true, value: height });
  });
});

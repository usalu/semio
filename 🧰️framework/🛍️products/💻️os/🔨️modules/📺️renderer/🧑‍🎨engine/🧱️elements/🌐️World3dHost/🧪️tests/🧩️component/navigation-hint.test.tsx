/** 🧭️ The navigation hint of a running tool gets out of the way after a camera move or a few seconds. */
// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { WORLD3D_NAVIGATION_HINT_MS, World3dNavigationHint } from "../../🎯️marquee-and-bridges/🟦️.tsx";

const hint = () => document.querySelector('[data-slot="world-navigation-hint"]')!;

describe("navigation hint", () => {
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("fades after its time and stays readable", () => {
    vi.useFakeTimers();
    render(<World3dNavigationHint text="Orbit" camera={{ position: [1, 1, 1] }} className="" />);
    expect(hint().getAttribute("data-faded")).toBeNull();
    act(() => void vi.advanceTimersByTime(WORLD3D_NAVIGATION_HINT_MS));
    expect(hint().getAttribute("data-faded")).toBe("true");
    expect(hint().textContent).toBe("Orbit");
  });

  it("fades with the first camera move and stays faded", () => {
    const view = render(<World3dNavigationHint text="Orbit" camera={{ position: [1, 1, 1] }} className="" />);
    view.rerender(<World3dNavigationHint text="Orbit" camera={{ position: [2, 1, 1] }} className="" />);
    expect(hint().getAttribute("data-faded")).toBe("true");
    view.rerender(<World3dNavigationHint text="Orbit" camera={{ position: [1, 1, 1] }} className="" />);
    expect(hint().getAttribute("data-faded")).toBe("true");
  });
});

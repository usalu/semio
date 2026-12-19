/** ⚡️ The device class of the window is measured once and again only after a resize: asking for it on every render forced a layout each time.
 *
 * @see ../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🟦️.tsx — `useCourseClass`
 */
import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useCourseClass } from "@semio-tech/course-react";

afterEach(() => void vi.unstubAllGlobals());

describe("⚡️ window class", () => {
  it("reads the window once for any number of renders and again after a resize", () => {
    const media = vi.fn(() => ({ matches: false }));
    vi.stubGlobal("matchMedia", media);
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 1400 });
    Object.defineProperty(window, "innerHeight", { configurable: true, value: 900 });
    const first = renderHook(() => useCourseClass());
    for (let render = 0; render < 20; render++) first.rerender();
    expect(first.result.current).toBe("laptop");
    expect(media).toHaveBeenCalledTimes(1);
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 400 });
    act(() => void window.dispatchEvent(new Event("resize")));
    first.rerender();
    expect(first.result.current).toBe("phone");
    expect(media).toHaveBeenCalledTimes(2);
  });
});

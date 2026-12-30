import * as React from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { revealScrollFocus, useScrollFocus } from "./focus.ts";
import fixture from "./focus.cases.json";

function Subject() {
  const ref = React.useRef<HTMLDivElement>(null);
  useScrollFocus(ref);
  return <div ref={ref} style={{ scrollPaddingBlockStart: "20px", scrollPaddingBlockEnd: "10px" }}><button>Target</button></div>;
}

afterEach(cleanup);

describe("scroll focus", () => {
  it.each(fixture.cases)("reveals $id", ({ top, bottom, expected }) => {
    const view = render(<Subject />);
    const button = view.getByRole("button");
    const port = button.parentElement!;
    vi.spyOn(port, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 10, 100, 170));
    vi.spyOn(button, "getBoundingClientRect").mockReturnValue(new DOMRect(0, top, 20, bottom - top));
    const scroll = vi.fn();
    port.scrollBy = scroll;
    button.focus();
    if (expected) expect(scroll).toHaveBeenCalledWith({ top: expected, behavior: "instant" });
    else expect(scroll).not.toHaveBeenCalled();
    view.unmount();
  });
  it("rechecks the focused target when band padding changes", () => {
    const view = render(<Subject />);
    const button = view.getByRole("button");
    const port = button.parentElement!;
    vi.spyOn(port, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 10, 100, 170));
    vi.spyOn(button, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 50, 20, 20));
    const scroll = vi.fn(); port.scrollBy = scroll;
    button.focus();
    expect(scroll).not.toHaveBeenCalled();
    port.style.scrollPaddingBlockStart = "60px";
    revealScrollFocus(port);
    expect(scroll).toHaveBeenCalledWith({ top: -20, behavior: "instant" });
    view.unmount();
  });
});

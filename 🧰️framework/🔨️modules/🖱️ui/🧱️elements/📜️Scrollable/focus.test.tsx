import * as React from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { revealScrollFocus, useScrollFocus } from "./focus.ts";
import fixture from "./focus.cases.json";

function Subject() {
  const ref = React.useRef<HTMLDivElement>(null);
  useScrollFocus(ref);
  return <div ref={ref} style={{ overflowY: "auto", scrollPaddingTop: "20px", scrollPaddingBottom: "10px" }}><button>Target</button></div>;
}

function viewport(button: HTMLElement) {
  const port = button.parentElement!;
  Object.defineProperties(port, {
    clientWidth: { value: 100 }, clientHeight: { value: 170 }, scrollHeight: { value: 500 },
  });
  port.scrollTop = 100;
  vi.spyOn(port, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 10, 100, 170));
  return port;
}

afterEach(cleanup);

describe("scroll focus", () => {
  it.each(fixture.cases)("reveals $id", ({ top, bottom, expected }) => {
    const view = render(<Subject />);
    const button = view.getByRole("button");
    const port = viewport(button);
    vi.spyOn(button, "getBoundingClientRect").mockReturnValue(new DOMRect(0, top, 20, bottom - top));
    button.focus();
    expect(port.scrollTop).toBe(100 + expected);
    view.unmount();
  });
  it("rechecks the focused target when band padding changes", () => {
    const view = render(<Subject />);
    const button = view.getByRole("button");
    const port = viewport(button);
    vi.spyOn(button, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 50, 20, 20));
    button.focus();
    expect(port.scrollTop).toBe(100);
    port.style.scrollPaddingTop = "60px";
    revealScrollFocus(port);
    expect(port.scrollTop).toBe(80);
    view.unmount();
  });
});

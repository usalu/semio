/** 🎯 A change of the active surface re-renders only the surfaces that gain or lose it; every other mounted surface, and the shell around them, stays untouched. */
import { act, fireEvent, render } from "@testing-library/react";
import * as React from "react";
import { describe, expect, it } from "vitest";
import { setSurfaceActiveRoot, useSurfaceActive } from "./../🟦️.tsx";

const renders: Record<string, number> = {};

const Frame: React.FC<{ readonly id: string }> = ({ id }) => {
  const ref = React.useRef<HTMLDivElement>(null);
  const [active, bind] = useSurfaceActive(ref);
  renders[id] = (renders[id] ?? 0) + 1;
  return <div ref={ref} data-testid={id} data-active={active ? "true" : "false"} {...bind} />;
};

describe("surface active subscription", () => {
  it("re-renders only the surfaces whose active state changes", () => {
    setSurfaceActiveRoot(null);
    const view = render(
      <>
        {["a", "b", "c", "d"].map((id) => (
          <Frame key={id} id={id} />
        ))}
      </>,
    );
    fireEvent.pointerDown(view.getByTestId("a"));
    expect(view.getByTestId("a").dataset.active).toBe("true");
    for (const id of ["a", "b", "c", "d"]) renders[id] = 0;
    act(() => fireEvent.pointerDown(view.getByTestId("b")));
    expect(view.getByTestId("a").dataset.active).toBe("false");
    expect(view.getByTestId("b").dataset.active).toBe("true");
    expect([renders.a, renders.b, renders.c, renders.d]).toEqual([1, 1, 0, 0]);
    act(() => fireEvent.pointerDown(view.getByTestId("b")));
    expect([renders.a, renders.b, renders.c, renders.d]).toEqual([1, 1, 0, 0]);
  });
});

import { afterEach, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { createRef } from "react";
import { WorldStatusRail, WorldStatusRow, worldStatusActionClass } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🪟️status-rail/🟦️.tsx";
import fixture from "./🧪️world-status-rail.json" with { type: "json" };

afterEach(cleanup);

it("uses the same accessible row and action in floating and framed-in layouts", () => {
  for (const floating of [false, true]) {
    const rail = createRef<HTMLElement>();
    let cancelled = 0;
    const { getByRole, unmount } = render(
      <WorldStatusRail floating={floating} framed={floating} ref={rail} data-safe-area-block={fixture.gap} style={{ insetBlockStart: fixture.gap }}>
        <WorldStatusRow role="status" aria-busy="true">
          {fixture.progress}
          <button type="button" className={worldStatusActionClass} onClick={() => void cancelled++}>{fixture.action}</button>
        </WorldStatusRow>
      </WorldStatusRail>,
    );
    expect(rail.current?.dataset.slot).toBe(fixture.surface);
    expect(rail.current?.dataset.safeAreaBlock).toBe(String(fixture.gap));
    expect(rail.current?.style.insetBlockStart).toBe(`${fixture.gap}px`);
    expect(rail.current?.hasAttribute("data-glass-chip")).toBe(floating);
    expect(getByRole("status").getAttribute("aria-busy")).toBe("true");
    fireEvent.click(getByRole("button", { name: fixture.action }));
    expect(cancelled).toBe(1);
    unmount();
  }
});

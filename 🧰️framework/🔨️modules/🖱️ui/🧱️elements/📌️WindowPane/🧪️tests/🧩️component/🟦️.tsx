import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { Pane, PaneHost } from "../../🟦️.tsx";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";

afterEach(cleanup);

const Harness: React.FC = () => {
  const [folded, setFolded] = React.useState(true);
  return (
    <PaneHost>
      <Pane id="actions-pane" anchor="top-left" icon="app-window" label={uiDataLabel("Actions")} folded={folded} onFoldToggle={() => setFolded((value) => !value)}>
        <div>Body</div>
      </Pane>
    </PaneHost>
  );
};

describe("⏯️ Pane chrome toggle ARIA", () => {
  it("exposes aria-expanded and aria-controls pointing at the pane it opens", () => {
    const view = render(<Harness />);
    const toggleOf = () => view.getByRole("button", { name: /Actions/u });
    const toggle = toggleOf();
    expect(toggle.getAttribute("data-slot")).toBe("window-pane-chrome-toggle");
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(toggle.getAttribute("aria-controls")).toBe("actions-pane");
    expect(view.container.querySelector("#actions-pane")).not.toBeNull();
    fireEvent.click(toggle);
    expect(toggleOf().getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(toggleOf());
    expect(toggleOf().getAttribute("aria-expanded")).toBe("false");
  });

  it("keeps the toggle mounted and focused across two toggles", () => {
    const view = render(<Harness />);
    const toggle = view.getByRole("button", { name: /Actions/u });
    toggle.focus();
    for (const expanded of ["true", "false"]) {
      fireEvent.click(toggle);
      expect(toggle.isConnected).toBe(true);
      expect(view.getByRole("button", { name: /Actions/u })).toBe(toggle);
      expect(document.activeElement).toBe(toggle);
      expect(toggle.getAttribute("aria-expanded")).toBe(expanded);
    }
  });
});

/** ♿️ A tree that shows only its empty state claims no tree role, so it owns no child that role forbids; `axe-core` is the independent checker. */
// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { Tree } from "@semio-tech/ui-react";
import axe from "axe-core";
import { afterEach, describe, expect, it } from "vitest";

afterEach(() => cleanup());

describe("empty tree roles", () => {
  it("claims no tree role while a tree shows only its empty state", async () => {
    const view = render(<Tree sections={[]} label="Empty" emptyState={<div aria-busy={false}>content</div>} />);
    expect(screen.queryByRole("tree")).toBeNull();
    const report = await axe.run(view.container, { runOnly: ["aria-required-children", "aria-allowed-attr", "aria-prohibited-attr"] });
    expect(report.violations.map((violation) => violation.id)).toEqual([]);
  });
});

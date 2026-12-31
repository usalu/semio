/** 🍞️ A shell notice is announced, closable, below the title bar, and never text on its own colour. */
// @vitest-environment jsdom
import surfaceRows from "../../../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TransientNotice } from "../../🟦️.tsx";

describe("transient notice", () => {
  afterEach(cleanup);

  for (const kind of ["info", "warning", "error", "fatal"] as const) {
    it(`is readable and closable: ${kind}`, () => {
      const close = vi.fn();
      const view = render(<TransientNotice notice={{ id: 1, message: "Die Änderung wurde abgelehnt.", kind }} closeLabel="Schließen" onClose={close} />);
      const notice = view.getByRole(kind === "info" ? "status" : "alert", { hidden: false });
      expect(notice.className).toContain("bg-popover");
      expect(notice.querySelector("[data-shared-border-scroll]")?.getAttribute("data-shared-border-scroll")).toBe(surfaceRows.notice.axis);
      expect(view.getByRole("button").hasAttribute("data-shared-border-cell")).toBe(true);
      expect(notice.className).toContain(surfaceRows.notice.anchor);
      expect((notice as HTMLElement).style.maxWidth).toBe("min(90%, 40rem)");
      fireEvent.click(view.getByRole("button", { name: "Schließen: Die Änderung wurde abgelehnt." }));
      expect(close).toHaveBeenCalledTimes(1);
    });
  }
});

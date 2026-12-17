import * as React from "react";
import { describe, expect, it } from "vitest";
import { render } from "@semio-tech/ui-react/test";
import { TransientNotice } from "../🟦️.tsx";

const refusals = { en: "Animated PNG files are not supported. Choose a still PNG.", de: "Animierte PNG-Dateien werden nicht unterstützt. Eine Einzelbild-PNG-Datei wählen." } as const;
const closeLabels = { en: "Close", de: "Schließen" } as const;

describe("🍞️ TransientNotice accessibility", () => {
  for (const locale of ["en", "de"] as const) {
    it(`announces the animated PNG refusal as an assertive alert named by its ${locale} text`, () => {
      const view = render(<TransientNotice notice={{ id: 1, message: refusals[locale], kind: "error", code: "raster.import.animated-png" }} closeLabel={closeLabels[locale]} onClose={() => {}} />);
      const alert = view.getByRole("alert");
      expect(alert.getAttribute("aria-live")).toBe("assertive");
      expect(alert.getAttribute("data-notice-code")).toBe("raster.import.animated-png");
      expect(alert.textContent).toContain(refusals[locale]);
      expect(view.getByRole("button", { name: `${closeLabels[locale]}: ${refusals[locale]}` })).toBeTruthy();
    });
  }

  it("keeps non-urgent notices polite", () => {
    const view = render(<TransientNotice notice={{ id: 2, message: "Saved", kind: "info" }} closeLabel="Close" onClose={() => {}} />);
    expect(view.getByRole("status").getAttribute("aria-live")).toBe("polite");
  });
});

/** 🛎️ The interrupted-run notice says what the distribution declares for that tool, else the shell's own words, in both languages. */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import product from "../../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🛍️product/🔣️.json" with { type: "json" };
import { InterruptedRunBand } from "../../🧯️interrupted-runs/🪟️band/🟦️.tsx";
import { ShellProductContext, type ShellProductV1 } from "../../🛍️product/🟦️.ts";

const shown = (locale: "en" | "de", toolId: string | null): string => {
  render(
    <ShellProductContext.Provider value={product as unknown as ShellProductV1}>
      <InterruptedRunBand run="Reconstruction" toolId={toolId} locale={locale} onRestart={null} onDismiss={() => undefined} />
    </ShellProductContext.Provider>,
  );
  return screen.getByRole("status").querySelector("span")!.textContent!;
};

describe("the interrupted-run notice", () => {
  afterEach(cleanup);
  for (const locale of ["en", "de"] as const) {
    it(`says what the distribution declares for the tool (${locale})`, () => {
      expect(shown(locale, "reconstruction")).toBe(product.interruptedRunNotices.reconstruction[locale]);
    });
    it(`names the run and keeps internal wording out otherwise (${locale})`, () => {
      const text = shown(locale, "alignment");
      expect(text).toContain("Reconstruction");
      expect(text).not.toMatch(/finali[sz]|abgeschlossene Ergebnisse/iu);
    });
  }
});

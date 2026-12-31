import * as React from "react";
import { createRequire } from "node:module";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BrowserDocumentOpeningV1 } from "../🟦️.tsx";
import { historyReprojectionStatus } from "@semio-tech/framework";
import openingProgress from "./opening-progress.json";
const { computeAccessibleName } = createRequire(import.meta.url)("dom-accessibility-api");
afterEach(cleanup);
const title = { en: "Opening your saved document…", de: "Ihr gespeichertes Dokument wird geöffnet…" } as const;

describe("opening progress", () => {
  for (const row of openingProgress) {
    it(`shows progress in ${row.locale} with total ${row.total}`, async () => {
      const onCancel = vi.fn(), view = render(<BrowserDocumentOpeningV1 locale={row.locale} progress={row} onCancel={onCancel} />);
      const bar = view.getByRole("progressbar");
      expect(view.getByRole("alertdialog", { name: title[row.locale as keyof typeof title] })).toBeTruthy();
      expect(computeAccessibleName(bar)).toBe(title[row.locale as keyof typeof title]);
      expect(bar.hasAttribute("value")).toBe(row.total > 0);
      if (row.total > 0) { expect(bar.getAttribute("max")).toBe(String(row.total)); expect(bar.getAttribute("value")).toBe(String(row.done)); }
      const cancel = view.getByRole("button", { name: row.cancel });
      expect(computeAccessibleName(cancel)).toBe(row.cancel);
      await userEvent.click(cancel);
      expect(onCancel).toHaveBeenCalledOnce();
      view.unmount();
    });
  }
});

it("formats unknown and known document-load totals in the history status", () => {
  for (const row of openingProgress) {
    const status = historyReprojectionStatus({ kind: "load", done: row.done, total: row.total }, "native", row.locale as "en" | "de");
    expect(status.text).toBe(row.total === 0 ? (row.locale === "de" ? `Dokument wird geladen: ${row.text}` : `Loading document: ${row.text}`) : "Loading document: 1200 of 5000");
    expect(status.total).toBe(row.total);
  }
});

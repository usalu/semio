/** 🚪️ An unconfirmed save never offers to discard at once: stay is focused and is what Escape does, discarding appears only after a file was saved, in English and German. */
// @vitest-environment jsdom
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { DocumentCloseDialog } from "../🟦️.tsx";

afterEach(cleanup);

describe("leaving a document whose save is not confirmed", () => {
  for (const [locale, stay, again, file, discard] of [["en", "Stay here", "Try again", "Save as file", "Discard and continue"], ["de", "Hier bleiben", "Erneut versuchen", "Als Datei speichern", "Verwerfen und fortfahren"]] as const) {
    it(`offers staying, trying again and a file, and discarding only afterwards (${locale})`, async () => {
      const done: string[] = [], user = userEvent.setup();
      const view = render(<DocumentCloseDialog name="House" locale={locale} failure={null} onKeep={() => done.push("stay")} onRetry={() => done.push("retry")} onSaveFile={async () => (done.push("file"), true)} onDiscard={() => done.push("discard")} />);
      expect(view.getAllByRole("button").map((button) => button.textContent)).toEqual([stay, again, file]);
      expect(document.activeElement?.textContent).toBe(stay);
      await user.keyboard("{Escape}");
      await user.click(view.getByRole("button", { name: again }));
      await user.click(view.getByRole("button", { name: file }));
      await waitFor(() => expect(view.getByRole("button", { name: discard })).toBeTruthy());
      expect(done).toEqual(["stay", "retry", "file"]);
    });
  }
});

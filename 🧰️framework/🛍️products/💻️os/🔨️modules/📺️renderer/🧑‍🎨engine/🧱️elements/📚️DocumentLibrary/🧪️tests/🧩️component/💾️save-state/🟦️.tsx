/** 🧪️ The top-bar save state says in words, per language, whether the document is stored and offers the ways out. */
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BrowserSaveStateV1 } from "../../../💾️save-state/🟦️.tsx";
import { documentLibraryTextV1 } from "../../../🟦️.tsx";
import { saveFailureTextV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import cases from "../../🧫️fixtures/💾️save-state/🔣️.json" with { type: "json" };

afterEach(cleanup);

describe.each(["en", "de"] as const)("BrowserSaveStateV1 in %s", (locale) => {
  it.each(cases)("$name", (row) => {
    const onTakeOver = vi.fn(), onSaveFile = vi.fn(), actions = row.actions as readonly ("takeOver" | "save")[];
    render(<BrowserSaveStateV1 locale={locale} {...row.state} onTakeOver={onTakeOver} onSaveFile={onSaveFile} />);
    const status = screen.getByRole("status"), buttons = [...status.querySelectorAll("button")];
    expect(status.getAttribute("data-semio-save-state")).toBe(row.attribute);
    const words = row.state.failure ? saveFailureTextV1(row.state.failure, locale) : row[locale]!;
    expect(words.length).toBeGreaterThan(0);
    expect(status.querySelector("span")!.textContent).toBe(words);
    expect(buttons.map((button) => button.textContent)).toEqual(actions.map((action) => documentLibraryTextV1(locale, action)));
    for (const button of buttons) fireEvent.click(button);
    expect(onTakeOver).toHaveBeenCalledTimes(actions.includes("takeOver") ? 1 : 0);
    expect(onSaveFile).toHaveBeenCalledTimes(actions.includes("save") ? 1 : 0);
  });
});

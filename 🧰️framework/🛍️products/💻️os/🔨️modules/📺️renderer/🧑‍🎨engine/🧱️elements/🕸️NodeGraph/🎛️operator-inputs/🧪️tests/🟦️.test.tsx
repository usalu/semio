// @vitest-environment jsdom
/** 🧪️ The in-place editors against the shared case: which port rows get one, what typed texts mean, and keyboard use of the buttons and fields. */

import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { operatorInputEditors, operatorInputPress, operatorInputValue, type OperatorInputEditor } from "../🟦️.ts";
import { OperatorInputEditors } from "../🖱️editors/🟦️.tsx";

const editors = () => operatorInputEditors(fixture.frame as never, fixture.size, JSON.stringify(fixture.hostSnapshot), fixture.catalogue as never, "de");
const labels = { edit: "{{name}} bearbeiten", reset: "Zurücksetzen", apply: "Übernehmen", tooLarge: "Datei zu groß" };

afterEach(cleanup);

describe("operator inputs", () => {
  it("puts one editor on each unwired input row that declares a control, sized by the row", () => {
    expect(editors().map(({ key, kind, name, value, choices, left, top, width, height }) => ({ key, kind, name, value, choices, left, top, width, height }))).toEqual(fixture.editors);
  });

  it.each(fixture.texts)("reads $text for a $kind", ({ kind, min, max, text, value, refused }) =>
    expect(operatorInputValue({ kind, min, max, choices: [{ value: "up", label: "Up" }] } as OperatorInputEditor, text)).toBe(refused ? undefined : value));

  it.each(fixture.presses)("presses a $kind holding $value", ({ kind, value, next }) => expect(operatorInputPress({ kind, value } as OperatorInputEditor)).toBe(next));

  it("sets values from reachable, named buttons and fields", () => {
    const set: unknown[] = [];
    const view = render(<OperatorInputEditors editors={editors()} labels={labels} onSet={(...row) => set.push(row)} />);
    fireEvent.click(view.getByRole("switch", { name: "ROUND bearbeiten" }));
    const number = view.getByRole("button", { name: "Wert bearbeiten: 2.5" });
    expect(number.tabIndex).toBe(0);
    fireEvent.click(number);
    const field = view.getByRole("textbox", { name: "Wert bearbeiten" });
    expect(document.activeElement).toBe(field);
    fireEvent.change(field, { target: { value: "4,5" } });
    fireEvent.submit(field.closest("form")!);
    fireEvent.click(view.getByRole("button", { name: "MODE bearbeiten: Auf" }));
    fireEvent.change(view.getByRole("combobox"), { target: { value: "down" } });
    fireEvent.click(view.getByRole("button", { name: "Wert bearbeiten: 2.5" }));
    fireEvent.keyDown(view.getByRole("textbox"), { key: "Escape" });
    expect(view.queryByRole("textbox")).toBeNull();
    expect(set).toEqual([["n", "round", true], ["n", "a", 4.5], ["n", "mode", "down"]]);
  });
});

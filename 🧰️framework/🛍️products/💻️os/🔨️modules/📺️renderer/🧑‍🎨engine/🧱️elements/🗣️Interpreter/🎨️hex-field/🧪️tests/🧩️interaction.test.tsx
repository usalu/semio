// @vitest-environment jsdom
import { fireEvent, render, cleanup } from "@testing-library/react/pure";
import { UiI18nProvider, createShellI18nInstance } from "@semio-tech/ui-react";
import { afterEach, describe, expect, it } from "vitest";
import { HexColourField } from "../🟦️.tsx";

afterEach(cleanup);

describe("hex color interaction", () => {
  it("refuses invalid text, restores on Escape, and commits Enter and blur once", () => {
    const commits: string[] = [];
    const view = render(
      <UiI18nProvider instance={createShellI18nInstance("en")}>
        <HexColourField id="base-colour" value="#33b3a6" label="Base color" labelledBy={undefined} disabled={false} onCommit={value => commits.push(value)} />
      </UiI18nProvider>,
    );
    const field = view.getByRole<HTMLInputElement>("textbox", { name: /^Base color:/ });
    fireEvent.change(field, { target: { value: "nonsense" } });
    fireEvent.keyDown(field, { key: "Enter" });
    expect(view.container.querySelector("[role=alert]")).not.toBeNull();
    fireEvent.keyDown(field, { key: "Escape" });
    expect(field.value).toBe("#33b3a6");
    expect(view.container.querySelector("[role=alert]")).toBeNull();
    fireEvent.change(field, { target: { value: "  1F77E0 " } });
    fireEvent.keyDown(field, { key: "Enter" });
    fireEvent.blur(field);
    expect(commits).toEqual(["#1f77e0"]);
  });
});

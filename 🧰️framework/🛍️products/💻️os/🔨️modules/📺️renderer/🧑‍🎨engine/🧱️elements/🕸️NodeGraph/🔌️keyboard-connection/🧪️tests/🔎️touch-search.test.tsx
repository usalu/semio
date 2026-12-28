// @vitest-environment jsdom
import { render, screen, fireEvent, cleanup } from "@testing-library/react";
import Ajv from "ajv";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./🔎️touch-search.json";
import { GraphSearchButton, touchSearchAvailable } from "../../🫥️empty-hint/🟦️.tsx";

afterEach(cleanup);

it("matches the language-neutral search availability contract and AJV oracle", () => {
  const oracle = new Ajv().compile(fixture.schema);
  for (const row of fixture.cases) {
    expect(oracle(row)).toBe(row.expected);
    expect(touchSearchAvailable(row.editable, row.flow, row.cluster, row.nodes)).toBe(row.expected);
  }
});

it.each([["en", "Search nodes"], ["de", "Knoten suchen"]] as const)("renders and activates the localized touch button in %s", (language, name) => {
  const search = vi.fn();
  render(<GraphSearchButton language={language} onSearch={search} />);
  const button = screen.getByRole("button", { name, hidden: true });
  expect(button.className).toContain("[@media(pointer:coarse)]:flex");
  expect(button.className.split(" ")).toContain("hidden");
  fireEvent.click(button);
  expect(search).toHaveBeenCalledOnce();
});

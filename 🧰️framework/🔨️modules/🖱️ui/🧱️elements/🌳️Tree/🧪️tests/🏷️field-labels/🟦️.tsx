// @vitest-environment jsdom
import { act, createElement, type ReactElement } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, it } from "vitest";
import { setUiLocale } from "../../../../🌐️i18n/🟦️.ts";
import { TreeRenameInput } from "../../✏️rename/🟦️.tsx";
import { TreeSearchBox } from "../../🔎️search/🎛️box/🟦️.tsx";
import cases from "./🔣️.json";

async function rendered(element: ReactElement): Promise<{ readonly label: string | null; readonly placeholder: string | null; readonly status: string }> {
  const container = document.body.appendChild(document.createElement("div"));
  const root = createRoot(container);
  await act(async () => root.render(element));
  const input = container.querySelector("input")!;
  const seen = { label: input.getAttribute("aria-label"), placeholder: input.getAttribute("placeholder"), status: container.querySelector("[role=status]")?.textContent ?? "" };
  await act(async () => root.unmount());
  container.remove();
  return seen;
}

afterEach(async () => { await setUiLocale("en"); });

it.each(cases)("names the tree fields in $locale", async ({ locale, search, none, count, rename }) => {
  await setUiLocale(locale as "en" | "de");
  const box = { onChange: () => {}, onEnterRows: () => {} };
  expect(await rendered(createElement(TreeSearchBox, { ...box, query: "", hits: undefined }))).toEqual({ label: search, placeholder: search, status: "" });
  expect((await rendered(createElement(TreeSearchBox, { ...box, query: "x", hits: 0 }))).status).toBe(none);
  expect((await rendered(createElement(TreeSearchBox, { ...box, query: "x", hits: 3 }))).status).toBe(count);
  expect((await rendered(createElement(TreeRenameInput, { value: "Cube", label: "Cube", onDone: () => {} }))).label).toBe(rename);
});

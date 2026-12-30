/** 🧪️ `TiledMapHost` place search: the neutral fixture, an ICU collator oracle and the keyboard-operated listbox. */
import overlay from "../../../../🧪️tests/overlay-layout.json";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { foldPlaceText, rankPlaces } from "../../🔎️place-search/🟦️.ts";
import { MapPlaceFinder } from "../../🔍️place-finder/🟦️.tsx";
import fixture from "../🧫️fixtures/🔎️place-search/🔣️.json";

const places = fixture.places.map((place) => ({ ...place, kind: "position" }));

describe("map place search", () => {
  afterEach(cleanup);

  it.each(fixture.folds)("folds $text", ({ text, folded, collator }) => {
    expect(foldPlaceText(text)).toBe(folded);
    if (collator) expect(new Intl.Collator("de", { sensitivity: "base" }).compare(text.trim(), folded)).toBe(0);
  });

  it.each(fixture.cases)("ranks $query", ({ query, ids }) => {
    expect(rankPlaces(query, places).map((place) => place.id)).toEqual(ids);
  });

  it.each([
    { language: "en", name: "Search places" },
    { language: "de", name: "Ort suchen" },
  ] as const)("offers the matches in a keyboard listbox ($language)", async ({ language, name }) => {
    const i18n = createShellI18nInstance(language);
    const onPick = vi.fn();
    const view = render(
      <UiI18nProvider instance={i18n}>
        <MapPlaceFinder places={places} onPick={onPick} />
      </UiI18nProvider>,
    );
    const input = view.getByRole("combobox", { name });
    const options = () => [...view.container.querySelectorAll('[role="option"]')];
    fireEvent.change(input, { target: { value: "zurich" } });
    expect(options().map((option) => option.textContent)).toEqual(["Zürich", "Zürich West", "Flughafen Zürich"]);
    const list = view.getByRole("listbox");
    expect(input.closest("[data-map-place-finder]")?.hasAttribute(overlay.frame)).toBe(true);
    expect(list.classList.contains(overlay.scroll)).toBe(true);
    for (const option of options()) expect(option.hasAttribute(overlay.cell)).toBe(true);
    Object.defineProperty(list, "clientHeight", { value: 24 });
    Object.defineProperties(options()[1]!, { offsetTop: { value: 24 }, offsetHeight: { value: 24 } });
    fireEvent.keyDown(input, { key: "ArrowDown" });
    expect(list.scrollTop).toBe(24);
    expect(input.getAttribute("aria-activedescendant")).toBe(options()[1]!.id);
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onPick).toHaveBeenCalledWith(expect.objectContaining({ id: "zh-west", kind: "position" }));
    expect(input.getAttribute("aria-expanded")).toBe("false");
    fireEvent.keyDown(input, { key: "Escape" });
    expect((input as HTMLInputElement).value).toBe("");
    fireEvent.change(input, { target: { value: "nonexistent-location" } });
    const status = view.getByRole("status");
    expect(status.hasAttribute(overlay.cell)).toBe(true);
    const frame = status.closest("[data-map-place-finder]");
    expect(frame?.hasAttribute(overlay.frame)).toBe(true);
    expect(frame?.firstElementChild?.classList.contains(overlay.scroll)).toBe(true);
    cleanup();
    disposeShellI18nInstance(i18n);
  });
});

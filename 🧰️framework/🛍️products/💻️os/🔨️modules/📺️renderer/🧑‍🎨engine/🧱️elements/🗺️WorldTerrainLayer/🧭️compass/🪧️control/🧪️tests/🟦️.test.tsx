// @vitest-environment jsdom
/** 🪧️ The view buttons and the north arrow by click and by key, in both languages. */
import { afterEach, expect, test } from "vitest";
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import { createTerrainCompassStore, TERRAIN_VIEW_CHORDS, type TerrainViewId } from "../../🟦️.ts";
import { WorldTerrainCompass } from "../🟦️.tsx";

afterEach(cleanup);

test("every view is a named button with its key, and the arrow turns against the heading", () => {
  for (const [locale, north, above] of [["en", "North up. View faces 90°", "View from above"], ["de", "Norden oben. Blickrichtung 90°", "Ansicht von oben"]] as const) {
    const store = createTerrainCompassStore();
    const asked: TerrainViewId[] = [];
    store.pilot((view) => asked.push(view));
    const host = document.body.appendChild(document.createElement("div"));
    host.tabIndex = 0;
    const view = render(<WorldTerrainCompass store={store} locale={locale} hostRef={{ current: host }} />, { container: host.appendChild(document.createElement("div")) });
    act(() => store.turn(90));
    const queries = within(view.container);
    fireEvent.click(queries.getByRole("button", { name: north }));
    fireEvent.click(queries.getByRole("button", { name: above }));
    expect(view.container.querySelector("svg")!.style.transform).toBe("rotate(-90deg)");
    for (const [name, chord] of Object.entries(TERRAIN_VIEW_CHORDS)) expect(view.container.querySelector(`[aria-keyshortcuts="${chord.label}"]`), name).not.toBeNull();
    host.focus();
    fireEvent.keyDown(host, { code: "Digit5", key: "%", shiftKey: true });
    fireEvent.keyDown(host, { code: "Digit5", key: "%", shiftKey: true, repeat: true });
    fireEvent.keyDown(host, { code: "Digit5", key: "%", shiftKey: true, ctrlKey: true });
    fireEvent.keyDown(host, { code: "Digit3", key: "3" });
    host.blur();
    fireEvent.keyDown(document.body, { code: "Digit6", shiftKey: true });
    expect(asked).toEqual(["north-up", "top", "east"]);
    view.unmount();
    host.remove();
  }
});

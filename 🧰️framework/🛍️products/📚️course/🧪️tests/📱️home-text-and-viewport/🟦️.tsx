/** 📱️ The home in the learner's text size: one tile list at every width, the opened page and the pager dock of a phone. */
import { act, render, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { UI_MOBILE_MAX_WIDTH_PX, UI_TABLET_MAX_WIDTH_PX } from "@semio-tech/ui-react/chrome";
import { HomeScreen, TEXT_SIZES, homeLayoutQueries, courseText, type CourseSession } from "@semio-tech/course-react";
import { Home, PAGES, PREFERENCES, STATE, atViewport, pane, stubSession } from "../🛠️home-grid-kit/🟦️.tsx";

describe("🏠️ the layout in the learner's text size", () => {
  it("measures the breakpoints in the text size", () => {
    expect(homeLayoutQueries(1)).toEqual({ narrow: `(max-width: ${UI_MOBILE_MAX_WIDTH_PX}px)`, medium: `(min-width: ${UI_MOBILE_MAX_WIDTH_PX + 1}px) and (max-width: ${UI_TABLET_MAX_WIDTH_PX}px)` });
    expect(homeLayoutQueries(1.5)).toEqual({ narrow: "(max-width: 1150px)", medium: "(min-width: 1151px) and (max-width: 1534px)" });
  });

  for (const [width, height, scale] of [[375, 812, 1], [430, 932, 1], [768, 1024, 1], [1024, 768, 1], [1440, 900, 1], [1920, 1080, 1], [2560, 1440, 1], [375, 812, 1.5]] as const) {
    const textSize = TEXT_SIZES.find((size) => size.scale === scale)!.value;
    it(`lists every tile once in reading order at ${width} × ${height} px in the text size "${textSize}", on a strip that is never swiped`, async () => {
      atViewport(width, height);
      render(<HomeScreen session={stubSession() as unknown as CourseSession} state={STATE} text={courseText("en")} locale="en" preferences={{ ...PREFERENCES, textSize }} onPreferences={() => undefined} />);
      const overview = document.querySelector('[data-grid-active] > [data-layered-overview]')!;
      expect(overview.getAttribute("data-mode")).toBe("strip");
      const grid = overview.querySelector<HTMLElement>(".course-home-grid")!;
      const cells = (): HTMLElement[] => [...grid.querySelectorAll<HTMLElement>(":scope > .course-home-cell, :scope > .contents > .course-home-cell")];
      await waitFor(() => expect(cells().map((cell) => cell.querySelector<HTMLElement>("[data-card]")?.dataset.card)).toEqual([...PAGES.slice(0, 4), "preferences"]));
      expect(grid.querySelectorAll("h1")).toHaveLength(1);
    });
  }
});

describe("🍰️ the tiles of a phone mount in slices", () => {
  it("mounts the tiles of the first screen with the first render and the rest one slice per frame, each cell keeping its place", async () => {
    atViewport(375, 812);
    render(<HomeScreen session={stubSession() as unknown as CourseSession} state={STATE} text={courseText("en")} locale="en" preferences={PREFERENCES} onPreferences={() => undefined} />);
    const grid = document.querySelector<HTMLElement>('[data-grid-active] > [data-layered-overview] .course-home-grid')!;
    const cells = (): HTMLElement[] => [...grid.querySelectorAll<HTMLElement>(":scope > .course-home-cell, :scope > .contents > .course-home-cell")];
    const total = cells().length;
    expect(total).toBe(5);
    expect(cells().filter((cell) => cell.querySelector("[data-card]") !== null).length).toBeLessThan(total);
    expect(cells().filter((cell) => cell.querySelector("[data-tile-pending]") !== null).length).toBeGreaterThan(0);
    await waitFor(() => expect(cells().filter((cell) => cell.querySelector("[data-card]") !== null)).toHaveLength(total));
    expect(grid.querySelector("[data-tile-pending]")).toBeNull();
  });

  it("mounts every tile at once where the screen is not a phone's", () => {
    atViewport(1440, 900);
    render(<HomeScreen session={stubSession() as unknown as CourseSession} state={STATE} text={courseText("en")} locale="en" preferences={PREFERENCES} onPreferences={() => undefined} />);
    const grid = document.querySelector<HTMLElement>('[data-grid-active] > [data-layered-overview] .course-home-grid')!;
    expect(grid.querySelector("[data-tile-pending]")).toBeNull();
  });
});

describe("🥞️ the opened page and the short viewport", () => {
  it("leaves the way back to the overview to the navbar: an opened page carries no button of the overview's own", async () => {
    render(<Home session={stubSession()} initial={{ screen: "home", page: "board" }} />);
    await act(async () => undefined);
    const overview = document.querySelector<HTMLElement>('[data-grid-active] > [data-layered-overview]')!;
    expect(pane("board").hasAttribute("data-opened")).toBe(true);
    expect(overview.querySelector("[data-layered-overview-button]")).toBeNull();
    expect(within(overview).queryByRole("button", { name: "Course overview" })).toBeNull();
    const stops = [...overview.querySelectorAll<HTMLElement>("button, a[href], [tabindex]:not([tabindex='-1'])")].filter((element) => element.closest("[inert]") === null);
    expect(stops.length).toBeGreaterThan(1);
    for (const stop of stops) expect(pane("board").contains(stop)).toBe(true);
  });

  it("puts the previous and next page of an opened page as footer chips of its frame on a phone, naming their pages", async () => {
    atViewport(375, 812);
    render(<Home session={stubSession()} initial={{ screen: "home", page: "board" }} />);
    await act(async () => undefined);
    expect(document.querySelector(".course-dock")).toBeNull();
    const frame = document.querySelector<HTMLElement>(".course-page-frame [data-window-frame]")!;
    const links = [...frame.querySelectorAll<HTMLElement>("a.course-page-next-link")];
    expect(links).toHaveLength(2);
    const names = links.map((link) => link.getAttribute("aria-label") ?? link.textContent ?? "");
    expect(names.every((name) => name.length > 0)).toBe(true);
    expect(new Set(names).size).toBe(2);
  });
});

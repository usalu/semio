/** 🔸️ The opens page step front tests of the 🏠️ home overview suite. */
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { HomeScreen, LEADERBOARD_POLL_MS, LeaderboardPage, homeCells, courseText, type CourseSession, type CourseState } from "@semio-tech/course-react";
import { Home, PAGES, PREFERENCES, STATE, boardOf, cardHost, fixture, held, pane, stubSession } from "../../🛠️home-grid-kit/🟦️.tsx";
import { cards, moveMouseOver, translation, weights } from "../🟣️harness/🟦️.tsx";

/** 🔹 Registers the opens page step front tests of the 🏠️ home overview suite. */
export function registerOpensPageStepFrontTests(): void {
  it("opens the page of the step in front whatever the address says, runs nothing, and closes it with Escape back to its card's heading link", async () => {
    window.history.replaceState(null, "", "#board");
    const session = stubSession();
    render(<Home session={session} initial={{ screen: "home", page: "heating" }} />);
    await act(async () => undefined);
    expect(session.open).not.toHaveBeenCalled();
    expect(window.location.hash).toBe("#board");
    expect(pane("board").hasAttribute("inert")).toBe(true);
    expect(pane("heating").hasAttribute("inert")).toBe(false);
    expect(within(pane("heating")).getByRole("heading", { level: 1, name: "Quiz heating" })).toBeTruthy();
    expect(cards()).toEqual([]);
    fireEvent.keyDown(document, { key: "Escape" });
    await act(async () => undefined);
    expect(session.open).toHaveBeenLastCalledWith({ screen: "home", page: "quizzes" });
    expect(cards()).toHaveLength(4);
    expect(session.startRun).not.toHaveBeenCalled();
    expect(session.resumeRun).not.toHaveBeenCalled();
  });
  it("starts the run a visitor asked for once they signed in, and forgets it when they close the sign-in", () => {
    const session = stubSession();
    const step = { screen: "home", page: "heating" } as const;
    const home = (state: Partial<CourseState>, identifying: boolean) => <HomeScreen session={session as unknown as CourseSession} state={{ ...STATE, step, ...state }} text={courseText("en")} locale="en" preferences={PREFERENCES} onPreferences={() => undefined} identifying={identifying} />;
    const visitor = { learner: undefined, learnerView: undefined, runs: {} };
    const start = (): HTMLElement => within(pane("heating")).getAllByRole("button").find((button) => /^Start/u.test(button.textContent?.trim() ?? ""))!;
    const { rerender } = render(home(visitor, false));
    fireEvent.click(start());
    expect(session.open).toHaveBeenLastCalledWith({ screen: "identity" });
    expect(session.startRun).not.toHaveBeenCalled();
    rerender(home(visitor, true));
    rerender(home({ runs: {} }, false));
    expect(session.startRun).toHaveBeenCalledTimes(1);
    expect((session.startRun.mock.calls as unknown[][])[0]![0]).toBe("heating");
    rerender(home(visitor, false));
    fireEvent.click(start());
    rerender(home(visitor, true));
    rerender(home(visitor, false));
    rerender(home({ runs: {} }, false));
    expect(session.startRun).toHaveBeenCalledTimes(1);
  });
  it("refreshes only the open quiz crowd when the leaderboard reports a submission", () => {
    const session = stubSession();
    const home = (state: Partial<CourseState>) => <HomeScreen session={session as unknown as CourseSession} state={{ ...STATE, ...state }} text={courseText("en")} locale="en" preferences={PREFERENCES} onPreferences={() => undefined} />;
    const { rerender } = render(home({}));
    expect(session.refreshCrowd).not.toHaveBeenCalled();
    rerender(home({ leaderboards: held(boardOf(8, 6), 2) }));
    rerender(home({ board: { period: "daily", quiz: "heating" }, leaderboards: { ...held(boardOf(8, 6), 2), ...held({ ...boardOf(3, 1), period: "daily", quiz: "heating", submissions: 8 }, 3) } }));
    expect(session.refreshCrowd).not.toHaveBeenCalled();
    const step = { screen: "home", page: "heating" } as const;
    rerender(home({ step }));
    expect(session.refreshCrowd.mock.calls).toEqual([["heating"]]);
    rerender(home({ step, submissions: 9, leaderboards: held({ ...boardOf(8, 6), submissions: 9 }, 4) }));
    expect(session.refreshCrowd.mock.calls).toEqual([["heating"], ["heating"]]);
    rerender(home({ submissions: 10 }));
    expect(session.refreshCrowd).toHaveBeenCalledTimes(2);
  });
  it("keeps one tile per page in the grid of the overview, a strip of panes behind it that renders only the opened page, and no swipe", () => {
    render(<Home session={stubSession()} />);
    const root = document.querySelector<HTMLElement>('[data-grid-active] > [data-layered-overview]')!;
    expect(root.dataset.mode).toBe("strip");
    for (const page of PAGES) {
      expect(cardHost(page).querySelector(".course-home-cell"), page).not.toBeNull();
      expect(pane(page).querySelector("[data-page]"), page).toBeNull();
    }
    const overlay = root.querySelector<HTMLElement>(":scope > [data-layered-overlay].course-home-grid")!;
    expect(getComputedStyle(overlay).display).not.toBe("none");
    expect(homeCells(PAGES, "desktop")["quizzes"]).toEqual({ column: 1, row: 0 });
  });
}

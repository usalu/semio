/** 🔶️ The replays language agnostic hierarchy tests of the 🏠️ home overview suite. */
import { cleanup } from "@testing-library/react";
import { type LayeredMode } from "@semio-tech/ui-react/chrome";
import { type HomeGrid } from "@semio-tech/course-react";
import { produce } from "immer";
import { FollowProvider, addressPages, parentPage, pagesWithin, previewCamera } from "@semio-tech/course-react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { learnerTag } from "@semio-tech/course";
import { HomeScreen, boardExcerpt, homeCells, homePages, courseText, type CourseSession } from "@semio-tech/course-react";
import { COURSE, Home, LEARNER, PAGES, PREFERENCES, QUIZZES, STATE, atViewport, boardOf, fixture, pane, stubSession } from "../../🛠️home-grid-kit/🟦️.tsx";
import followedLayouts from "../../../🧫️fixtures/👀️follow/🔣️.json";
import { DESKTOP_CELLS_OF_THE_REFERENCE, TABLET_CELLS_OF_THE_REFERENCE, cards } from "../🟣️harness/🟦️.tsx";

/** 🔷 Registers the replays language agnostic hierarchy tests of the 🏠️ home overview suite. */
export function registerReplaysLanguageAgnosticHierarchyTests(): void {
  it("offers one named link for each overview destination", () => {
    render(<Home session={stubSession()} course={COURSE} />);
    for (const page of fixture.navigation.pages) {
      const card = within(screen.getByRole("region", { name: page }));
      expect(card.getAllByRole("link", { name: page })).toHaveLength(fixture.navigation.linksToPage);
      expect(card.queryAllByRole("button", { name: /^(Explore|Full leaderboard|All badges|Open)$/u })).toHaveLength(fixture.navigation.duplicateOpenButtons);
    }
  });
  it("keeps the card grid at 900 px when the window is short", () => {
    atViewport(900, 300);
    const props = { session: stubSession() as unknown as CourseSession, state: STATE, text: courseText("en"), locale: "en" as const, preferences: PREFERENCES, onPreferences: () => undefined };
    const { rerender } = render(<HomeScreen {...props} introductionPage="board" />);
    const overview = document.querySelector("[data-grid-active] > [data-layered-overview]")!;
    expect(overview.getAttribute("data-mode")).toBe("strip");
    expect(overview.querySelector(":scope > [data-layered-overlay].course-home-grid")).not.toBeNull();
    rerender(<HomeScreen {...props} introductionPage="prefs" />);
    expect(overview.getAttribute("data-mode")).toBe("strip");
    for (const page of PAGES) expect(document.querySelector(`[data-element-alias="course.home.${page}"].course-home-cell`)).not.toBeNull();
  });
  it("replays language-agnostic hierarchy children, parents and addresses", () => {
    const course = { ...COURSE, quizzes: COURSE.quizzes.map((quiz, index) => ({ ...quiz, id: `q${index}` })), topics: fixture.hierarchy.topics };
    for (const vector of fixture.hierarchy.scopes) expect(pagesWithin(vector.page ?? undefined, course), vector.page ?? "root").toEqual(vector.pages);
    for (const vector of fixture.hierarchy.parents) expect(parentPage(vector.page, course), vector.page).toBe(vector.parent ?? undefined);
    expect(addressPages(course)).toEqual([...PAGES, "energy", "parametric", "q0", "q1", "q2", "q3"]);
    expect(pagesWithin("quizzes", COURSE)).toEqual(QUIZZES);
    expect(parentPage("physics", COURSE)).toBe("quizzes");
  });
  it("keeps the active grid free of an inherited camera and gives every grid behind it that pointer", () => {
    const pointer = { x: 0.25, y: 0.75 };
    const followed = { x: 1, y: 0 };
    const cases = [
      { active: true, followed: undefined, inherited: pointer, expected: undefined },
      { active: true, followed, inherited: pointer, expected: followed },
      { active: false, followed: undefined, inherited: pointer, expected: pointer },
      { active: false, followed, inherited: undefined, expected: undefined },
    ] as const;
    for (const item of cases) {
      const actual = previewCamera(item.active, item.followed, item.inherited);
      const oracle = produce({ camera: item.active ? item.followed : item.inherited }, (draft) => draft);
      expect(actual).toEqual(item.expected);
      expect(actual).toEqual(oracle.camera);
    }
  });
  it("opens nested topic grids while keeping parents mounted and empty topics as accessible placeholders", async () => {
    const session = stubSession();
    const course = { ...COURSE, topics: fixture.hierarchy.topics!.map((topic) => ({ ...topic, quizzes: topic.id === "energy" ? [...QUIZZES] : [] })) };
    render(<Home session={session} course={course} />);
    const user = userEvent.setup();
    await user.click(within(screen.getByRole("region", { name: "Quizzes" })).getByRole("link", { name: "Quizzes" }));
    expect(cards().map((card) => card.dataset.card)).toEqual(["topic:energy", "topic:parametric"]);
    expect(pane("quizzes").hasAttribute("data-opened")).toBe(true);
    await user.click(within(screen.getByRole("region", { name: "Energy" })).getByRole("link", { name: "Energy" }));
    expect(cards().map((card) => card.dataset.card)).toEqual(QUIZZES.map((id) => `quiz:${id}`));
    expect(pane("quizzes").hasAttribute("data-opened")).toBe(true);
    expect(pane("energy").hasAttribute("data-opened")).toBe(true);
    await user.keyboard("{Escape}");
    expect(session.open).toHaveBeenLastCalledWith({ screen: "home", page: "quizzes" });
    await user.click(within(screen.getByRole("region", { name: "Parametric Design" })).getByRole("link", { name: "Parametric Design" }));
    expect(pane("parametric").hasAttribute("data-opened")).toBe(true);
    expect(within(pane("parametric")).getByText("Quizzes for this topic are coming soon.")).toBeTruthy();
    expect(within(pane("parametric")).queryByRole("button")).toBeNull();
    expect(session.startRun).not.toHaveBeenCalled();
  }, 60_000);
  for (const order of fixture.orders) {
    it(`orders the pages of a course with ${order.quizzes.length} quizzes`, () => {
      expect(homePages()).toEqual(order.pages);
    });
  }
  for (const vector of fixture.cells) {
    it(`lays the pages of ${vector.quizzes} quizzes on the ${vector.grid} strip where their cards sit`, () => {
      const order = fixture.orders.find((candidate) => candidate.quizzes.length === vector.quizzes)!;
      expect(homeCells(order.pages, vector.grid)).toEqual(vector.cells);
    });
  }
  it("keeps the strip cells of the five root pages those of the reference layout", () => {
    const pages = homePages();
    expect(homeCells(pages, "desktop")).toEqual(DESKTOP_CELLS_OF_THE_REFERENCE);
    expect(homeCells(pages, "tablet")).toEqual(TABLET_CELLS_OF_THE_REFERENCE);
  });
  for (const excerpt of fixture.excerpts) {
    it(`cuts the leaderboard excerpt ${excerpt.id}`, () => {
      const board = boardOf(excerpt.ranks, excerpt.mine);
      const cut = boardExcerpt({ ...board, rows: [...board.rows].reverse() }, excerpt.mine === null ? undefined : learnerTag(LEARNER));
      expect(cut.top.map((entry) => entry.rank)).toEqual(excerpt.top);
      expect(cut.own?.rank ?? null).toBe(excerpt.own);
    });
  }
  it("lays five named card sections in reading order over their immediate pages, each heading linking its page", () => {
    render(<Home session={stubSession()} />);
    const shown = cards();
    expect(shown.map((card) => card.getAttribute("data-card"))).toEqual(["learner", "quizzes", "board", "badges", "preferences"]);
    const names = shown.map((card) => document.getElementById(card.getAttribute("aria-labelledby") ?? "")?.textContent);
    expect(names).toEqual(["Ada", "Quizzes", "Leaderboard", "Badges", "Settings"]);
    for (const [index, card] of shown.entries()) {
      expect(screen.getByRole("region", { name: names[index]! })).toBe(card);
      expect(within(card).getByRole("link", { name: names[index]! }).getAttribute("href")).toBe(`#${PAGES[index]}`);
      expect(card.className.split(" ")).toContain("course-tile");
    }
    expect([...document.querySelectorAll('[data-grid-active] > [data-layered-overview] > [data-layered-strip] > [data-layered-pane]')].map((element) => element.getAttribute("data-layered-pane"))).toEqual(PAGES);
    for (const page of PAGES) {
      expect(pane(page).hasAttribute("inert")).toBe(true);
      expect(pane(page).getAttribute("aria-hidden")).toBe("true");
    }
    expect(screen.getAllByRole("heading", { level: 1 }).map((heading) => heading.textContent)).toEqual(["Grid course"]);
    expect(screen.getAllByRole("heading", { level: 2 })).toHaveLength(5);
    for (const button of screen.queryAllByRole("button")) expect(button.textContent?.trim() || button.getAttribute("aria-label")).toBeTruthy();
  });
  it("offers each quiz exactly its start, resume or play-again action, and the last result only after a submission", () => {
    render(<Home initial={{ screen: "home", page: "quizzes" }} session={stubSession()} />);
    const actions = (name: string): readonly string[] =>
      within(screen.getByRole("region", { name }))
        .getAllByRole("button")
        .map((button) => button.textContent?.trim() ?? "");
    expect(actions("Quiz physics")).toEqual(["Start (Medium)"]);
    expect(actions("Quiz heating")).toEqual(["Resume (Medium)"]);
    expect(actions("Quiz cooling")).toEqual(["View last result", "Again (Medium)"]);
    expect(actions("Quiz demand")).toEqual(["View last result", "Resume (Expert)"]);
    expect(within(screen.getByRole("region", { name: "Quiz cooling" })).getByText(/Best result 100 % \(Hard\)/u)).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Quiz demand" })).getByText(/Best result 50 % \(Easy\)/u)).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Quiz cooling" })).getByText("Earned here: 🔥 Heating expert")).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Quiz heating" })).getByText("In progress")).toBeTruthy();
    cleanup();
    render(<Home session={stubSession()} />);
    expect(within(screen.getByRole("region", { name: "Ada" })).getByText("Rank 7 of 8")).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Badges" })).getByText("1 of 2 badges earned")).toBeTruthy();
  });
  it("shows the top five, a gap and the own row in the leaderboard card, and opens the leaderboard page in its place", async () => {
    const session = stubSession();
    render(<Home session={session} />);
    const board = screen.getByRole("region", { name: "Leaderboard" });
    const list = within(board).getByRole("list");
    const lines = within(list).getAllByRole("listitem");
    expect(lines.map((line) => line.querySelector(".course-board-rank")?.textContent ?? "own")).toEqual(["1", "2", "3", "own"]);
    expect(lines.at(-1)!.textContent).toContain("7");
    expect(lines.at(-1)!.hasAttribute("data-me")).toBe(true);
    await userEvent.setup().click(within(board).getByRole("link", { name: "Leaderboard" }));
    expect(session.open).toHaveBeenLastCalledWith({ screen: "home", page: "board" });
    expect(window.location.hash).toBe("#board");
    expect(cards()).toEqual([]);
    expect(pane("board").hasAttribute("inert")).toBe(false);
    expect(screen.getByRole("heading", { level: 1, name: "Leaderboard" })).toBeTruthy();
    expect(session.refreshLeaderboard).toHaveBeenCalled();
  });
}

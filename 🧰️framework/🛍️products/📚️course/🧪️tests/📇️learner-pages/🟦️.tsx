/** 📇️ The learner's own pages: switching identity asks first — an anonymous learner is told the progress cannot be
 * recovered and has to say so explicitly, a pseudonymous or named one is told how to come back —, the runs table names
 * every column with a header cell and each run's challenge and points, missing values are spoken, and a badge shows whether it is earned as an icon and in
 * words, never by colour or opacity alone. Names are computed by `dom-accessibility-api` (through `@testing-library`).
 *
 * @see https://www.w3.org/WAI/WCAG22/Understanding/error-prevention-legal-financial-data.html — confirm what cannot be undone
 * @see https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html
 */

import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { learnerTag, type CourseView, type Identity, type LearnerView } from "@semio-tech/course";
import { BadgesCard, BadgesPage, LearnerCard, LearnerPage, COURSE_LOCALES, identityDraft, initialsOf, formatScore, courseText, type CourseSession, type CourseState } from "@semio-tech/course-react";

const LEARNER = "a".repeat(32);
const text = (en: string, de: string) => ({ en, de });

const COURSE: CourseView = {
  id: "pages",
  title: text("Pages course", "Seitenkatalog"),
  introduction: { title: text("How it works", "So geht es"), paragraphs: [text("Classify, sort and match.", "Klassifiziere, sortiere und ordne zu.")] },
  quizzes: [{ id: "heating", emoji: "🔥", title: text("Heating", "Heizen"), description: text("About heating.", "Über das Heizen."), tasks: [{ id: "u-values", kind: "matching", title: text("U-values", "U-Werte") }] }],
  badges: [
    { id: "heating-expert", emoji: "🔥", label: text("Heating expert", "Heiz-Profi"), description: text("All right in heating.", "Alles richtig beim Heizen.") },
    { id: "all-done", emoji: "🏁", label: text("All done", "Alles erledigt"), description: text("Every quiz once.", "Jedes Quiz einmal.") },
  ],
};

function state(identity: Identity): CourseState {
  const learnerView: LearnerView = {
    learner: LEARNER,
    identity,
    runs: [
      { run: "1".repeat(32), quiz: "heating", challenge: "expert", status: "open", startedAt: 10 },
      { run: "2".repeat(32), quiz: "heating", challenge: "hard", status: "submitted", score: 0.997, points: 299.1, startedAt: 20, submittedAt: 30 },
    ],
    badges: [{ badge: "heating-expert", run: "2".repeat(32), at: 30 }],
    best: { heating: { challenge: "hard", score: 0.997, points: 299.1 } },
    total: 299.1,
  };
  return { step: { screen: "home" }, trail: { back: [], forward: [] }, introduced: true, learner: { id: LEARNER, identity }, course: COURSE, learnerView, runs: {}, awards: {}, board: { period: "all-time" }, leaderboards: {}, crowds: {}, asked: [] };
}

function stubSession() {
  return { open: vi.fn(), resumeRun: vi.fn(async () => undefined), forgetLearner: vi.fn() };
}

const ANONYMOUS: Identity = { kind: "anonymous" };
const NAMED: Identity = { kind: "pseudonym", handle: "Ada" };
const act = (): void => undefined;

describe("📇️ switching identity", () => {
  it("tells an anonymous learner that the progress cannot be recovered and forgets only on the explicit answer", async () => {
    const session = stubSession();
    const user = userEvent.setup();
    const name = `Anonymous #${learnerTag(LEARNER)}`;
    render(
      <div className="course-app">
        <main>
          <LearnerPage session={session as unknown as CourseSession} state={state(ANONYMOUS)} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} busy={false} act={act} />
        </main>
      </div>,
    );
    const opener = screen.getByRole("button", { name: "Switch identity" });
    await user.click(opener);
    expect(session.forgetLearner).not.toHaveBeenCalled();
    const dialog = screen.getByRole("alertdialog", { name: "Switch identity?" });
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    expect(document.getElementById(dialog.getAttribute("aria-describedby") ?? "")?.textContent).toBe(
      `You are anonymous, so this browser holds the only key to your progress. If you switch, your runs, scores and badges stay on the leaderboard as “${name}”, but nobody – you included – can ever continue them.`,
    );
    expect(document.querySelector("main")?.hasAttribute("inert")).toBe(true);
    expect(document.activeElement).toBe(within(dialog).getByRole("button", { name: "Keep this identity" }));
    await user.keyboard("{Enter}");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(document.querySelector("main")?.hasAttribute("inert")).toBe(false);
    expect(document.activeElement).toBe(opener);
    expect(session.forgetLearner).not.toHaveBeenCalled();

    await user.click(opener);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(session.forgetLearner).not.toHaveBeenCalled();

    await user.click(opener);
    await user.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Switch and give up this progress" }));
    expect(session.forgetLearner).toHaveBeenCalledTimes(1);
  });

  it("tells a pseudonymous learner how to come back, on the card and on the profile page, in both languages", async () => {
    const told = { en: "Your progress stays saved. To come back, enter “Ada” again when you are asked how you want to appear – on this or any other device.", de: "Dein Fortschritt bleibt gespeichert. Um zurückzukommen, gib „Ada“ erneut ein, wenn du gefragt wirst, wie du erscheinen möchtest – auf diesem oder einem anderen Gerät." };
    const labels = { en: { open: "Switch identity", title: "Switch identity?", keep: "Keep this identity" }, de: { open: "Identität wechseln", title: "Identität wechseln?", keep: "Identität behalten" } };
    for (const locale of COURSE_LOCALES) {
      const session = stubSession();
      const user = userEvent.setup();
      const { unmount } = render(<LearnerPage session={session as unknown as CourseSession} state={state(NAMED)} text={courseText(locale)} locale={locale} view={{ opened: true, revealed: false }} busy={false} act={act} />);
      await user.click(screen.getByRole("button", { name: labels[locale].open }));
      const dialog = screen.getByRole("alertdialog", { name: labels[locale].title });
      expect(document.getElementById(dialog.getAttribute("aria-describedby") ?? "")?.textContent).toBe(told[locale]);
      expect(
        within(dialog)
          .getAllByRole("button")
          .map((button) => button.textContent?.trim()),
      ).toEqual([labels[locale].keep, labels[locale].open]);
      await user.tab();
      await user.tab();
      expect(dialog.contains(document.activeElement)).toBe(true);
      await user.click(within(dialog).getByRole("button", { name: labels[locale].open }));
      expect(session.forgetLearner).toHaveBeenCalledTimes(1);
      unmount();
    }
  });
});

describe("📇️ signing in and the profile", () => {
  const signedOut = { ...state(ANONYMOUS), learner: undefined, learnerView: undefined };

  it("offers the three identities as radio rows on the home tile and opens the dialog after the choice with the one chosen", async () => {
    const session = stubSession();
    const user = userEvent.setup();
    render(<LearnerCard session={session as unknown as CourseSession} state={signedOut} text={courseText("en")} locale="en" revealed={false} onOpen={() => undefined} />);
    const radios = screen.getAllByRole("radio") as HTMLInputElement[];
    expect(radios.map((radio) => radio.value)).toEqual(["anonymous", "pseudonym", "name"]);
    expect(radios.map((radio) => radio.checked)).toEqual([false, true, false]);
    expect(screen.getByRole("heading", { name: "Sign in" })).toBeTruthy();
    await user.click(radios[2]!);
    await user.click(screen.getByRole("button", { name: "Continue" }));
    expect(identityDraft.peek()).toBe("name");
    expect(session.open).toHaveBeenCalledWith({ screen: "identity" });
    identityDraft.clear();
  });

  it("shows a signed-out learner the page with one panel of choices and the notice, in both languages", () => {
    for (const locale of COURSE_LOCALES) {
      const text = courseText(locale);
      const { unmount } = render(<LearnerPage session={stubSession() as unknown as CourseSession} state={signedOut} text={text} locale={locale} view={{ opened: true, revealed: false }} busy={false} act={act} />);
      expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(text("course.identity.signIn"));
      expect(screen.getAllByRole("radio")).toHaveLength(3);
      expect(screen.getByText(text("course.identity.publicShown"))).toBeTruthy();
      expect(screen.getByText(text("course.identity.publicKey"))).toBeTruthy();
      unmount();
    }
  });

  it("abbreviates a name to the letters of its first two words and shows the avatar, the kind and the best result of every quiz played", () => {
    expect(initialsOf("Ada Lovelace")).toBe("AL");
    expect(initialsOf("Ada")).toBe("A");
    expect(initialsOf("Anonymous #a1b2")).toBe("A");
    expect(initialsOf("émile zola jr")).toBe("ÉZ");
    render(<LearnerPage session={stubSession() as unknown as CourseSession} state={state(NAMED)} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} busy={false} act={act} />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Ada");
    expect(document.querySelector('[data-slot="avatar"]')?.textContent).toBe("A");
    expect(screen.getAllByRole("heading", { level: 2 }).map((heading) => heading.textContent)).toEqual(["Your profile", "Your results", "Your badges"]);
    expect(document.querySelector('[data-slot="profile-results"] li')?.textContent).toContain("Best result 100 % (Hard)");
  });

  it("asks before signing out, tells what that means and returns to the overview only on the explicit answer", async () => {
    const session = stubSession();
    const user = userEvent.setup();
    render(<div className="course-app"><main><LearnerPage session={session as unknown as CourseSession} state={state(NAMED)} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} busy={false} act={act} /></main></div>);
    await user.click(screen.getByRole("button", { name: "Sign out" }));
    const dialog = screen.getByRole("alertdialog", { name: "Sign out?" });
    expect(session.forgetLearner).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Stay signed in" }));
    expect(session.forgetLearner).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Sign out" }));
    await user.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Sign out" }));
    expect(session.forgetLearner).toHaveBeenCalledTimes(1);
    expect(session.open).toHaveBeenCalledWith({ screen: "home" }, true);
  });
});

describe("📇️ the runs table", () => {
  it("names every column with a header cell, the actions one for assistive technology only, and speaks what is missing", () => {
    render(<LearnerPage session={stubSession() as unknown as CourseSession} state={state(NAMED)} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} busy={false} act={act} />);
    const table = screen.getByRole("table", { name: "Your runs" });
    const head = within(table).getAllByRole("row")[0]!;
    expect([...head.children].map((cell) => cell.tagName)).toEqual(["TH", "TH", "TH", "TH", "TH", "TH", "TH", "TH"]);
    expect(within(head).getAllByRole("columnheader").map((cell) => cell.textContent)).toEqual(["Quiz", "Status", "Challenge", "Score", "Points", "Started", "Submitted", "Actions"]);
    expect(head.lastElementChild?.querySelector(".sr-only")?.textContent).toBe("Actions");
    const open = within(table).getAllByRole("row")[2]!;
    const cells = within(open).getAllByRole("cell");
    expect(cells[0]?.textContent).toBe("In progress");
    expect(cells[1]?.textContent).toBe("Expert");
    expect([...cells[2]!.children].map((part) => [part.getAttribute("aria-hidden"), part.className, part.textContent])).toEqual([
      ["true", "", "–"],
      [null, "sr-only", "No score"],
    ]);
    expect(cells[3]?.querySelector(".sr-only")?.textContent).toBe("No points");
    expect(cells[5]?.querySelector(".sr-only")?.textContent).toBe("Not submitted");
    expect(within(open).getByRole("button", { name: "Resume (Expert)" })).toBeTruthy();
  });

  it("names each run's challenge and its points of the most that challenge gives, in both languages", () => {
    for (const [locale, expected] of [
      ["en", ["Hard", "299.1 of 300", "Points: 299.1"]],
      ["de", ["Schwer", "299,1 von 300", "Punkte: 299,1"]],
    ] as const) {
      const { unmount } = render(<LearnerPage session={stubSession() as unknown as CourseSession} state={state(NAMED)} text={courseText(locale)} locale={locale} view={{ opened: true, revealed: false }} busy={false} act={act} />);
      const submitted = within(screen.getByRole("table")).getAllByRole("row")[1]!;
      const cells = within(submitted).getAllByRole("cell");
      expect([cells[1]?.textContent, cells[2]?.textContent, cells[3]?.textContent]).toEqual([expected[0], formatScore(0.997, locale), expected[1]]);
      expect(screen.getByText(expected[2])).toBeTruthy();
      unmount();
    }
  });
});

describe("📇️ badges", () => {
  it("shows on the card whether a badge is earned as an icon and says it in words, not by colour or opacity alone", () => {
    render(<BadgesCard state={state(NAMED)} text={courseText("en")} locale="en" revealed={false} onOpen={() => undefined} />);
    const tiles = within(screen.getByRole("region", { name: "Badges" })).getAllByRole("listitem");
    expect(tiles.map((tile) => tile.querySelector(".sr-only")?.textContent)).toEqual(["Heating expert: Earned", "All done: Not yet earned"]);
    expect(tiles.map((tile) => tile.getAttribute("data-state"))).toEqual(["earned", "locked"]);
    expect(tiles.map((tile) => tile.querySelector("[data-badge-mark]")?.getAttribute("data-badge-mark"))).toEqual(["check", "lock"]);
    for (const tile of tiles) {
      const mark = tile.querySelector("[data-badge-mark]");
      expect(mark?.getAttribute("aria-hidden")).toBe("true");
      expect(mark?.className).toMatch(/bg-transparent/u);
      expect(mark?.className).not.toMatch(/bg-background|-bottom-px|-right-px/u);
      expect(mark?.className).toMatch(/\bsize-tiny\b/u);
      expect(mark?.querySelector("svg")?.getAttribute("fill")).toBe("none");
      expect(tile.className).not.toMatch(/opacity-/u);
    }
    for (const tile of tiles) expect(tile.hasAttribute("data-shared-border-cell")).toBe(true);
    expect(tiles[0]?.parentElement?.hasAttribute("data-shared-border-group")).toBe(true);
  });

  it("shows the same state on the badges page beside the words", () => {
    render(<BadgesPage state={state(NAMED)} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} />);
    const badges = within(screen.getByRole("region", { name: "Badges" })).getAllByRole("listitem");
    expect(badges.map((badge) => badge.getAttribute("data-state"))).toEqual(["earned", "locked"]);
    expect(badges.map((badge) => badge.querySelector("[data-badge-mark]")?.getAttribute("data-badge-mark"))).toEqual(["check", "lock"]);
    expect(within(badges[1]!).getByText("Not yet earned")).toBeTruthy();
    expect(within(badges[0]!).getByText(/^Earned on /u)).toBeTruthy();
  });
});

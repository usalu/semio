/** 🟠️ The zooms hovered topic pans tests of the 🏠️ home overview suite. */
import { placePeers } from "@semio-tech/course-react";
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { transform } from "lightningcss";
import { expect, it, vi } from "vitest";
import { UI_MOBILE_MAX_WIDTH_PX, UI_TABLET_MAX_WIDTH_PX } from "@semio-tech/ui-react/chrome";
import { roomScope } from "@semio-tech/course";
import { EMPTY_PRESENCE_VIEW, Glyph, LeaderboardCard, LeaderboardPage, PresenceProvider, courseText, textPresentation, type PresenceView, type CourseSession } from "@semio-tech/course-react";
import { quizStylesheet as stylesheet } from "@semio-tech/course-react/stylesheet";
import { COURSE, Home, PAGES, SNOW_EMOJI, STATE, fixture, pane, stubSession } from "../../🛠️home-grid-kit/🟦️.tsx";
import { SNOW_TEXT, SPACING, gridStrip, gridVeil, layerRules, moveMouseOver, peer, translation } from "../🟣️harness/🟦️.tsx";

/** 🟡 Registers the zooms hovered topic pans tests of the 🏠️ home overview suite. */
export function registerZoomsHoveredTopicPansTests(): void {
  it("keeps every leaderboard heading and number on one line, letting only learner names wrap", () => {
    const declarations = new Map<string, Readonly<Record<string, unknown>>>();
    transform({
      filename: "🎨️.css",
      code: new TextEncoder().encode(stylesheet),
      visitor: {
        Rule: {
          style(rule) {
            for (const selector of rule.value.selectors) {
              const name = selector.map((part) => (part.type === "class" ? part.name : "")).join("");
              if (name === "course-nowrap" || name === "course-name" || name === "course-num") declarations.set(name, Object.fromEntries(rule.value.declarations.declarations.map((declaration) => [declaration.property, declaration.value])));
            }
          },
        },
      },
    });
    expect(declarations.get("course-nowrap")).toEqual({ "white-space": "nowrap", hyphens: "none", "overflow-wrap": "normal" });
    expect(declarations.get("course-name")).toEqual({ hyphens: "none", "overflow-wrap": "anywhere" });
    expect(declarations.get("course-num")).toMatchObject({ "white-space": "nowrap", hyphens: "none", "overflow-wrap": "normal" });

    const session = stubSession() as unknown as CourseSession;
    render(
      <>
        <LeaderboardCard session={session} state={STATE} text={courseText("en")} locale="en" revealed={false} onOpen={() => undefined} />
        <LeaderboardPage session={session} state={STATE} text={courseText("en")} locale="en" view={{ opened: true, revealed: false }} />
      </>,
    );
    const tables = screen.getAllByRole("table");
    expect(tables).toHaveLength(1);
    for (const table of tables) {
      const heads = within(table).getAllByRole("columnheader");
      expect(heads.length).toBeGreaterThanOrEqual(4);
      for (const head of heads) expect(head.classList.contains("course-nowrap"), head.textContent ?? "").toBe(true);
      for (const name of within(table).getAllByRole("rowheader")) {
        expect(name.classList.contains("course-name")).toBe(true);
        expect(name.classList.contains("course-nowrap")).toBe(false);
      }
      for (const cell of within(table).getAllByRole("cell")) {
        if (!/^[\d.,\s:%–APM]+$/u.test(cell.textContent ?? "") || cell.getAttribute("colspan") !== null) continue;
        const holder = cell.classList.contains("course-nowrap") || cell.classList.contains("course-num") ? cell : cell.querySelector(".course-nowrap");
        expect(holder?.textContent, cell.textContent ?? "").toBe(cell.textContent);
      }
    }
  });
  it("shows emoji in text presentation, so every glyph comes from the monochrome emoji face", () => {
    expect(textPresentation(SNOW_EMOJI)).toBe(SNOW_TEXT);
    expect(textPresentation("\u{1F525}")).toBe("\u{1F525}");
    const { container } = render(<Glyph emoji={SNOW_EMOJI} />);
    const glyph = container.querySelector(".course-glyph")!;
    expect(glyph.getAttribute("aria-hidden")).toBe("true");
    expect([...(glyph.textContent ?? "")].map((char) => char.codePointAt(0))).toEqual([0x2744, 0xfe0e]);
    expect(stylesheet).toMatch(/\.course-glyph \{[^}]*font-variant-emoji: text;/u);
  });
  it("takes its breakpoints from the design system", () => {
    expect(fixture.breakpoints).toEqual({ mobileMaxPx: UI_MOBILE_MAX_WIDTH_PX, tabletMaxPx: UI_TABLET_MAX_WIDTH_PX });
  });
}

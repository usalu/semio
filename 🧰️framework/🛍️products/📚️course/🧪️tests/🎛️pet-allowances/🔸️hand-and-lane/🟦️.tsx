/** 🔸️ The hand and the lane tests of the 🐾️ pet companions suite: what a press never takes from the quiz, and that nothing of the quiz is a perch or a prop for the pets. */
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { type ReactElement } from "react";
import { describe, expect, it } from "vitest";
import type { SheetClassificationTask } from "@semio-tech/course";
import { CardIcon, ClassificationTaskView, HomeScreen, COURSE_PET_CONTROLS, COURSE_PET_KEEPOUTS, COURSE_PET_SURFACES, CourseCard, initialCourseState, courseText, type CourseStep } from "@semio-tech/course-react";
import { RunScreen } from "@semio-tech/course-react/modules/run/.tsx";
import { ResultsScreen } from "@semio-tech/course-react/modules/results/.tsx";
import { PREFERENCES, text } from "../../🪛️pet-companions-kit/🟦️.tsx";
import { OPEN_RUN, SHEET, homeAt, idleSession, submittedRun } from "../🟢️harness/🟦️.tsx";

/** 🏷️ What the quiz once marked for the pets to lift, steal or match: nothing of it exists any more, on any screen. */
const PET_MARKS = "[data-pet-prop], [data-pet-topic]";

/** 🔹 Registers the hand and the lane tests of the 🐾️ pet companions suite. */
export function registerHandAndLaneTests(): void {
  describe("the hand and the lane", () => {
    it("never takes a press from what of the quiz acts on one — a grip, a drop zone — and marks nothing for the pets, not even the item a drag carries", () => {
      const task: SheetClassificationTask = {
        kind: "classification",
        id: "climates",
        title: text("Climates", "Klimazonen"),
        prompt: text("Assign each place its climate.", "Ordne jedem Ort sein Klima zu."),
        categories: [{ id: "hot", label: text("Hot", "Heiß") }],
        items: [
          { id: "desert", label: text("Desert", "Wüste") },
          { id: "fjord", label: text("Fjord", "Fjord") },
        ],
      };
      render(
        <div className="course-app">
          <main id="course-main">
            <CourseCard id="task" card="task" icon={<CardIcon icon="info" />} title="Climates">
              <ClassificationTaskView task={task} answer={undefined} onAnswer={() => undefined} text={courseText("en")} locale="en" />
            </CourseCard>
          </main>
        </div>,
      );
      const grips = [...document.querySelectorAll<HTMLElement>("[data-course-grip]")];
      expect(grips).toHaveLength(2);
      for (const grip of grips) expect(grip.closest(COURSE_PET_CONTROLS)).toBe(grip);
      const zones = [...document.querySelectorAll<HTMLElement>("[data-course-drop]")];
      expect(zones.map((zone) => zone.dataset.courseDrop)).toEqual(["pool", "category:hot"]);
      for (const zone of zones) expect(zone.closest(COURSE_PET_CONTROLS)).toBe(zone);
      expect(screen.getByRole("heading", { name: "Climates" }).closest(COURSE_PET_CONTROLS)).toBeNull();
      expect(document.querySelectorAll(PET_MARKS)).toHaveLength(0);

      fireEvent.pointerDown(grips[0]!, { button: 0, clientX: 10, clientY: 10 });
      act(() => void window.dispatchEvent(new PointerEvent("pointermove", { clientX: 60, clientY: 40 })));
      expect(document.querySelector(".course-drag-ghost")).not.toBeNull();
      expect(document.querySelectorAll(PET_MARKS)).toHaveLength(0);
      act(() => void window.dispatchEvent(new PointerEvent("pointerup", { clientX: 60, clientY: 40 })));
      expect(document.querySelector(".course-drag-ghost")).toBeNull();
    });

    it("lets the pets stand on the footer line alone and keep clear of the bar, the items and the drop zones: no card, chip or row is a perch", () => {
      expect(COURSE_PET_SURFACES).toBe(".course-app > footer");
      expect(COURSE_PET_KEEPOUTS.split(",").map((part) => part.trim())).toEqual(["[data-course-item]", "[data-course-drop]", ".course-app > header"]);
    });

    it("marks no quiz card of the overview and no task of an opened quiz's page for the pets", () => {
      const home = (step: CourseStep): ReactElement => <HomeScreen session={idleSession()} state={homeAt(step)} text={courseText("en")} locale="en" preferences={PREFERENCES} onPreferences={() => undefined} />;
      const { rerender } = render(home({ screen: "home", page: "quizzes" }));
      expect([...document.querySelectorAll<HTMLElement>("[data-card^='quiz:']")].map((card) => card.dataset.card).sort()).toEqual(["quiz:cooling", "quiz:heating"]);
      expect(document.querySelectorAll(PET_MARKS)).toHaveLength(0);
      rerender(home({ screen: "home", page: "heating" }));
      const page = [...document.querySelectorAll<HTMLElement>("[data-page]")].find((row) => row.dataset.page === "quiz:heating")!;
      const list = page.querySelector<HTMLOListElement>("[data-card=course-tasks] ol")!;
      expect(within(list).getAllByRole("listitem").length).toBeGreaterThan(0);
      expect(document.querySelectorAll(PET_MARKS)).toHaveLength(0);
    });

    it("marks nothing of a run for the pets — a classification's chips, a matching's item rows and cards, a sorting's rows — and nothing of a sorting's results", () => {
      render(<RunScreen session={idleSession()} state={initialCourseState({ introduced: true, runs: { [OPEN_RUN.run]: OPEN_RUN } })} run={OPEN_RUN.run} text={courseText("en")} locale="en" />);
      const steps = within(screen.getByRole("navigation", { name: "Tasks" })).getAllByRole("button");
      for (const step of steps) {
        fireEvent.click(step);
        expect(document.querySelectorAll("li[data-course-drag], [data-course-item]").length + document.querySelectorAll("li").length).toBeGreaterThan(0);
        expect(document.querySelectorAll(PET_MARKS), step.textContent ?? "").toHaveLength(0);
      }
    });

    it("marks nothing of the results for the pets", () => {
      const view = submittedRun();
      render(<ResultsScreen session={idleSession()} state={initialCourseState({ introduced: true, runs: { [view.run]: view } })} run={view.run} others="never" text={courseText("en")} locale="en" />);
      expect(document.querySelectorAll("tr").length).toBeGreaterThan(0);
      expect(document.querySelectorAll(PET_MARKS)).toHaveLength(0);
      expect(SHEET.tasks.length).toBeGreaterThan(0);
    });
  });
}

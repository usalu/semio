/** 🎛️ Choosing every option in the heating quiz's matching tasks completes and scores: each choice of a select is one answer and a bounded number of renders — an event loop or a re-render storm would freeze the page, as a headless Chromium once seemed to — and the answer read back from the selects is the answer the view reported, complete and scoreable. `@testing-library/user-event` operates the selects as a browser does and is the third-party oracle of the interaction.
 *
 * @see ../🧫️fixtures/🎛️matching-select-flow/🔣️.json
 * @see ../../🎯️targets/⚛️react/🔨️modules/🃏️matching/🟦️.tsx
 * @see https://testing-library.com/docs/user-event/utility/#selectoptions
 */

import { Profiler, useState, type ReactElement } from "react";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import { answerComplete, scoreTask, sheetOf, type Answer, type Challenge, type MatchingAnswer, type MatchingTask, type MatchingTaskResult, type Quiz, type SheetMatchingTask } from "@semio-tech/course";
import { MatchingTaskView, courseText } from "@semio-tech/course-react";
import heating from "../../../../../🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/❓️quiz/🔣️.json";
import flow from "../🧫️fixtures/🎛️matching-select-flow/🔣️.json";

const quiz = heating as unknown as Quiz;

function Harness(props: { readonly task: SheetMatchingTask; readonly answers: MatchingAnswer[]; readonly renders: { count: number } }): ReactElement {
  const [answer, setAnswer] = useState<MatchingAnswer | undefined>(undefined);
  return (
    <Profiler id="view" onRender={() => void (props.renders.count += 1)}>
      <MatchingTaskView
        task={props.task}
        answer={answer}
        onAnswer={(next) => {
          if (next.kind !== "matching") return;
          props.answers.push(next);
          setAnswer(next);
        }}
        text={courseText("de")}
        locale="de"
      />
    </Profiler>
  );
}

afterEach(cleanup);

describe("🎛️ matching select flow", () => {
  for (const seed of flow.seeds) {
    const sheet = sheetOf(quiz, seed, flow.challenge as Challenge);
    sheet.tasks.forEach((sheetTask, index) => {
      if (sheetTask.kind !== "matching") return;
      it(`completes and scores the heating task ${index + 1} (${sheetTask.id}) when every select is chosen (seed ${seed})`, async () => {
        const answers: MatchingAnswer[] = [];
        const renders = { count: 0 };
        render(<Harness task={sheetTask} answers={answers} renders={renders} />);
        const user = userEvent.setup();
        const total = sheetTask.items.length * sheetTask.dimensions.length;
        await waitFor(() => expect(screen.getAllByRole("combobox")).toHaveLength(total), { timeout: 10_000 });
        const settled = renders.count;
        await new Promise((resolve) => setTimeout(resolve, 100));
        expect(renders.count - settled, "idle renders").toBeLessThanOrEqual(flow.maxRendersWithoutChoice);
        let chosen = 0;
        for (const select of screen.getAllByRole("combobox") as HTMLSelectElement[]) {
          const free = [...select.options].find((option) => option.value !== "" && !option.disabled);
          if (free === undefined) continue;
          const before = renders.count;
          await user.selectOptions(select, free.value);
          chosen += 1;
          expect(select.value, select.getAttribute("aria-label") ?? "").toBe(free.value);
          expect(renders.count - before, `renders of choice ${chosen}`).toBeLessThanOrEqual(flow.maxRendersPerChoice);
        }
        expect(chosen).toBeGreaterThan(0);
        expect(answers).toHaveLength(chosen);
        const read: Record<string, Record<string, number>> = {};
        for (const select of screen.getAllByRole("combobox") as HTMLSelectElement[]) {
          if (select.value === "") continue;
          const name = select.getAttribute("aria-label") ?? "";
          const item = sheetTask.items.find((candidate) => name.endsWith(candidate.label.de));
          const dimension = sheetTask.dimensions.find((candidate) => name.startsWith(candidate.quantity.label.de));
          if (item !== undefined && dimension !== undefined) (read[dimension.id] ??= {})[item.id] = Number(select.value);
        }
        const reported = answers.at(-1)!;
        expect(reported.assignments).toEqual(read);
        const answer: Answer = reported;
        expect(answerComplete(sheetTask, answer)).toBe(true);
        const task = quiz.tasks.find((candidate) => candidate.id === sheetTask.id)!;
        const result = scoreTask(task, sheetTask, answer);
        expect(result).toBeDefined();
        expect(result!.kind).toBe("matching");
        const scored = result as MatchingTaskResult;
        expect(Number.isFinite(scored.score)).toBe(true);
        expect(scored.score).toBeGreaterThanOrEqual(0);
        expect(scored.score).toBeLessThanOrEqual(1);
        const perfect: Record<string, Record<string, number>> = {};
        for (const dimension of sheetTask.dimensions) {
          const used = new Set<number>();
          for (const item of sheetTask.items) {
            const truth = (task as MatchingTask).items.find((candidate) => candidate.id === item.id)!.values[dimension.id]!;
            const card = dimension.cards!.findIndex((value, index) => value === truth && !used.has(index));
            used.add(card);
            (perfect[dimension.id] ??= {})[item.id] = card;
          }
        }
        const best = scoreTask(task, sheetTask, { kind: "matching", assignments: perfect }) as MatchingTaskResult;
        expect(best.score).toBe(1);
        expect(scored.score).toBeLessThanOrEqual(best.score);
      }, 60_000);
    });
  }
});

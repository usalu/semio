/** 📱️ On a phone (375 × 812) home is the same grid as on a desktop, one column of tiles as wide as the screen that the
 * learner scrolls and taps through — and a quiz is
 * playable from start to results without anything spilling over the edge of the screen or scrolling the screen sideways. On hard every guess field lies within the screen, is tall
 * enough to hit and takes its guess, and the categories keep their descriptions to themselves.
 * @see ../../🎭️e2e/🎚️config/🟦️.ts — the `phone` project that holds this phone
 * @see ../../🎭️e2e/🚶️learner/🟦️.ts — the learner these specs drive */
import { COURSE, PAR, titleLink, activeOverview, answerRun, answerTask, showing, boxOf, card, enter, expect, expectFeedback, goHome, handle, openTask, openTaskById, playQuiz, quizOf, restingPage, screen, shownBest, shownTask, shownText, submitRun, swipeTo, taskOf, test, touchAssignClassification, touchSwipe, unresolvedLabels, type Device } from "../../🎭️e2e/🚶️learner/🟦️.ts";

import phone from "./🔣️.json" with { type: "json" };

/** ↔️ How many pixels the document is wider than the screen. */
async function overflow(device: Device): Promise<number> {
  return device.page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
}

/** 📜️ How many pixels the screen in front scrolls sideways at most: every box of it that scrolls, but for the frames in
 * which a table scrolls on its own and the task strip, a scrolling row of cells by design. */
async function sideways(device: Device): Promise<number> {
  return device.page.evaluate(() =>
    Math.max(
      0,
      ...[...document.querySelectorAll<HTMLElement>("#course-main, #course-main *")]
        .filter((box) => box.closest("[inert]") === null && /auto|scroll/u.test(getComputedStyle(box).overflowX) && box.firstElementChild?.tagName !== "TABLE" && !box.matches(".course-steps-scroll"))
        .map((box) => box.scrollWidth - box.clientWidth),
    ),
  );
}

test("home is the same grid on a phone, one tile list page by page, and a quiz is playable", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("de");
  expect(learner.page.viewportSize()).toEqual({ width: 375, height: 812 });
  await enter(learner, { kind: "anonymous" });
  const column = async (ids: readonly string[]): Promise<void> => {
    await expect.poll(async () => {
      const boxes = [];
      for (const id of ids) boxes.push(await boxOf(card(learner.page, id).locator("[data-overview-card]")));
      return boxes.every((box, index) => Math.round(box.x) === Math.round(boxes[0]!.x) && Math.round(box.width) === Math.round(boxes[0]!.width) && box.width >= 300 && (index === 0 || box.y >= boxes[index - 1]!.y + boxes[index - 1]!.height - 1));
    }, { message: `${ids.join(", ")} form one column of tiles in order, each as wide as the phone` }).toBe(true);
  };
  await column(["learner", "quizzes", "assignments", "clips", "board", "badges", "prefs"]);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  expect(await unresolvedLabels(learner)).toEqual([]);
  await titleLink(learner.page, "quizzes").tap();
  await expect(learner.page.locator('[data-course-grid="quizzes"][data-grid-active]')).toBeVisible();
  await column(COURSE.topics.map((topic) => topic.id));
  await titleLink(learner.page, "energy").tap();
  await expect(learner.page.locator('[data-course-grid="energy"][data-grid-active]')).toBeVisible();
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  const quiz = quizOf("cooling");
  await expect(card(learner.page, quiz.id).getByRole("heading")).toHaveText(quiz.title.de);
  await column(["physics", "ventilation", "heating", "cooling", "demand"]);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  await playQuiz(learner, quiz.id);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  expect(await sideways(learner)).toBe(0);
  await answerRun(learner, quiz, "perfect");
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  expect(await sideways(learner)).toBe(0);
  await submitRun(learner);
  expect((await expectFeedback(learner, quiz, "perfect")).score).toBe(100);
  await expect(screen(learner.page, "results").getByRole("heading", { level: 1 })).toContainText(quiz.title.de);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  expect(await sideways(learner)).toBe(0);
  await goHome(learner);
  expect(await shownBest(learner, quiz.id)).toEqual({ challenge: "medium", points: PAR.medium, par: PAR.medium });
});

test("a hard run on a phone: every guess field lies within the screen, is tall enough to hit and takes its guess", async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "pseudonym", handle: handle("Phone Guesser") });
  const quiz = quizOf("physics");
  await playQuiz(learner, quiz.id, "hard");
  const steps = screen(learner.page, "run").locator("nav button");
  for (let index = 0; index < quiz.tasks.length; index++) {
    await openTask(learner, index);
    await expect(screen(learner.page, "task").locator('[aria-busy="true"]')).toHaveCount(0);
    const fields = screen(learner.page, "task").locator("[data-course-item] input");
    for (const field of await fields.all()) {
      const box = await boxOf(field);
      expect(box.x, "a guess field starts on the screen").toBeGreaterThanOrEqual(0);
      expect(box.x + box.width, "a guess field ends on the screen").toBeLessThanOrEqual(375);
      expect(box.height, "a guess field is at least 44 px tall").toBeGreaterThanOrEqual(44);
      await expect(field).toHaveCSS("font-size", "16px");
    }
    const task = taskOf(quiz, await shownTask(learner));
    if (task.kind === "classification") for (const category of task.categories!) if (category.description !== undefined) expect(await shownText(learner)).not.toContain(category.description.en);
    await answerTask(learner, quiz, "perfect");
    await expect(steps.nth(index).locator("[data-complete]")).toBeVisible();
    expect(await overflow(learner)).toBeLessThanOrEqual(0);
    expect(await sideways(learner)).toBe(0);
  }
  await submitRun(learner);
  expect((await expectFeedback(learner, quiz, "perfect", "hard")).points).toBe(PAR.hard);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  expect(await sideways(learner)).toBe(0);
  expect(await unresolvedLabels(learner)).toEqual([]);
});

test("a narrow phone can jump to course pages without loading hidden media or quiz crowds", async ({ device }) => {
  const learner = await device("en");
  const { page } = learner;
  const crowdRequests: string[] = [];
  const pdfRequests: string[] = [];
  const pdfPath = new RegExp(phone.pdfPattern, "u");
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname === "/queries" && request.method() === "POST") {
      const envelope = request.postDataJSON() as { readonly kind?: string; readonly arguments?: readonly number[] } | null;
      if (envelope?.kind === "course.crowd") {
        const query = JSON.parse(new TextDecoder().decode(new Uint8Array(envelope.arguments ?? []))) as { readonly quiz: string };
        crowdRequests.push(query.quiz);
      }
    }
    if (pdfPath.test(url.pathname)) pdfRequests.push(request.url());
  });
  await page.setViewportSize({ width: phone.width, height: phone.height });
  await enter(learner, { kind: "anonymous" });
  await showing(learner, "everything");
  const jumpTo = async (destination: string): Promise<void> => {
    await page.evaluate((target) => (window.location.hash = target), destination);
    await expect.poll(() => new URL(page.url()).hash).toBe(`#${destination}`);
  };
  await expect(page.locator("[data-course-grid]")).toHaveCount(phone.rootGrids);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);
  const controls = await page.locator("nav [data-course-nav]:visible").all();
  expect(controls.length, "the navigation keeps its ways").toBeGreaterThan(0);
  for (const control of controls) {
    const box = await boxOf(control);
    expect(box.width).toBeGreaterThanOrEqual(phone.minimumTouchTarget);
    expect(box.height).toBeGreaterThanOrEqual(phone.minimumTouchTarget);
    expect(box.y).toBeGreaterThanOrEqual(0);
    await expect(control).toBeInViewport({ ratio: 1 });
  }

  await jumpTo("clips");
  const clips = activeOverview(page);
  const poster = card(page, phone.visibleClip).locator("img");
  await expect(poster).toBeVisible();
  await expect.poll(() => poster.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0);
  await expect.poll(() => clips.locator("[data-layered-overlay] [data-clip-poster] img").evaluateAll((images, reach) => images.filter((image) => {
    const loaded = (image as HTMLImageElement).complete && (image as HTMLImageElement).naturalWidth > 0;
    const { top, bottom } = image.getBoundingClientRect();
    return loaded && (bottom < -reach || top > window.innerHeight + reach);
  }).length, phone.height), { message: "no poster far beyond the screen has been loaded: the tiles of a list load their media when they come near" }).toBe(0);
  await jumpTo(phone.directClip);
  await expect(page.locator(`[data-page="clip:${phone.directClip}"] img`)).toBeVisible();
  await page.locator('[data-course-nav="overview"]').tap();
  await jumpTo("assignments");
  await jumpTo(phone.assignment);
  const assignment = page.locator(`[data-page="assignment:${phone.assignment}"]`);
  await expect(assignment).toBeVisible();
  await expect(assignment.locator("iframe")).toHaveCount(0);
  await expect(assignment.getByRole("link", { name: "Open in new tab" })).toHaveAttribute("href", pdfPath);
  await expect(assignment.getByRole("link", { name: "Download" })).toHaveAttribute("href", pdfPath);
  expect(pdfRequests).toEqual([]);
  expect(crowdRequests).toHaveLength(phone.idleCrowdRequests);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);

  await page.setViewportSize(phone.landscape);
  expect(await overflow(learner)).toBeLessThanOrEqual(0);

  await page.locator('[data-course-nav="overview"]').tap();
  await jumpTo("quizzes");
  await jumpTo("energy");
  await jumpTo("physics");
  await expect(page.locator('[data-page="quiz:physics"]')).toBeVisible();
  await expect.poll(() => [...new Set(crowdRequests)]).toEqual(["physics"]);
});

test("holding a dragged quiz item at the phone edge reaches and assigns a distant category", async ({ device }) => {
  const learner = await device("en");
  const { page } = learner;
  await page.setViewportSize({ width: 375, height: 560 });
  await enter(learner, { kind: "anonymous" });
  const quiz = quizOf("physics");
  await playQuiz(learner, quiz.id);
  await openTaskById(learner, quiz.tasks.find((task) => task.kind === "classification")!.id);
  await touchAssignClassification(page);
});

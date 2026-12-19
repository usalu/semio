/** 🥞️ Nested overview grids share live inert previews, glass, pan, zoom and accessible navigation. */
import type { Locator } from "@playwright/test";
import { COURSE, QUIZZES, activeOverview, boxOf, card, titleLink, enter, expect, handle, openGrid, pane, showing, playQuiz, screen, test, way, type Device } from "../../🎭️e2e/🚶️learner/🟦️.ts";

const SCOPES = [{ id: undefined, pages: ["learner", "quizzes", "assignments", "clips", "board", "badges", "prefs"] }, { id: "quizzes", pages: COURSE.topics.map((topic) => topic.id) }, { id: "energy", pages: ["physics", "ventilation", "heating", "cooling", "demand"] }];

/** 🔬️ The immediate layer, excluding the nested preview grids. */
function layer(device: Device, name: string) {
  return activeOverview(device.page).locator(`:scope > [data-layered-${name}]`);
}

/** 🧭️ How far the strip is panned away from its home corner, in percent of its own size: the previous scope's last click leaves the pointer on the explore control in the far corner of the card, so the pan starts there. */
/** 🔲️ The room of the active grid: its overlay without the bands of the navigation and the footer, beneath which the pages run. */
function gridBox(learner: Parameters<typeof layer>[0]): Promise<{ x: number; y: number; width: number; height: number }> {
  return layer(learner, "overlay").evaluate((overlay) => {
    const [rect, style] = [overlay.getBoundingClientRect(), getComputedStyle(overlay)];
    const [top, bottom] = [Number.parseFloat(style.paddingTop), Number.parseFloat(style.paddingBottom)];
    return { x: rect.x, y: rect.y + top, width: rect.width, height: rect.height - top - bottom };
  });
}

function panned(strip: Locator): Promise<number> {
  return strip.evaluate((node) => {
    const [, x, y] = /translate(?:3d)?\((-?[\d.]+)%, (-?[\d.]+)%/u.exec(node.style.transform) ?? [];
    return x === undefined || y === undefined ? Number.POSITIVE_INFINITY : Math.max(Math.abs(Number(x)), Math.abs(Number(y)));
  });
}

test("home, topics and energy preserve the layered glass grid and immediate reading order", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "pseudonym", handle: handle("Nested Grid") }, true);
  await showing(learner, "peak");
  for (const scope of SCOPES) {
    if (scope.id !== undefined) await openGrid(learner, scope.id);
    const root = activeOverview(learner.page);
    await expect(root).toHaveAttribute("data-mode", "strip");
    await expect(root).toHaveAttribute("data-pan", "pointer");
    expect(await layer(learner, "overlay").locator("[data-layered-card]").evaluateAll((cards) => cards.map((node) => node.getAttribute("data-layered-card")))).toEqual(scope.pages);
    await expect
      .poll(async () => {
        const frame = await gridBox(learner);
        const boxes = [];
        for (const id of scope.pages) boxes.push(await boxOf(card(learner.page, id).locator("[data-overview-card]")));
        const inside = boxes.every((box) => box.x >= frame.x - 1 && box.x + box.width <= frame.x + frame.width + 1 && box.y >= frame.y - 1);
        const reading = boxes.every((box, index) => index === 0 || box.y > boxes[index - 1]!.y + 1 || (Math.abs(box.y - boxes[index - 1]!.y) <= 1 && box.x >= boxes[index - 1]!.x + boxes[index - 1]!.width - 1));
        const apart = boxes.every((box, index) => boxes.slice(index + 1).every((other) => box.x + box.width <= other.x + 1 || other.x + other.width <= box.x + 1 || box.y + box.height <= other.y + 1 || other.y + other.height <= box.y + 1));
        return { inside, reading, apart };
      }, { message: `${scope.id ?? "root"}: every card sits inside the room between the navigation and the footer, in reading order and apart from the others (the footer may resize the grid while others come and go)` })
      .toEqual({ inside: true, reading: true, apart: true });
    for (const id of scope.pages) {
      await expect(pane(learner.page, id)).toHaveAttribute("inert", "");
      await expect(pane(learner.page, id)).not.toHaveAttribute("data-opened", "");
    }
  }
  for (const quiz of QUIZZES.filter((quiz) => COURSE.topics.find((topic) => topic.id === "energy")!.quizzes.includes(quiz.id))) {
    await learner.page.evaluate((id) => (window.location.hash = id), quiz.id);
    await expect(pane(learner.page, quiz.id)).toHaveAttribute("data-opened", "");
    for (const task of quiz.tasks) await expect(pane(learner.page, quiz.id)).toContainText(task.title.en);
    await openGrid(learner);
  }
  await expect(screen(learner.page, "run")).toHaveCount(0);
});

test("each nested grid pans under glass, reveals crisp screen-sized previews and zooms into a child", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "anonymous" }, true);
  await showing(learner, "peak");
  for (const scope of SCOPES) {
    await learner.page.emulateMedia({ reducedMotion: "no-preference" });
    await openGrid(learner, scope.id);
    const root = activeOverview(learner.page);
    const frame = await gridBox(learner);
    const strip = layer(learner, "strip");
    const veil = layer(learner, "veil");
    await learner.page.mouse.move(frame.x + 2, frame.y + 2, { steps: 4 });
    await expect.poll(() => panned(strip)).toBeLessThan(1);
    const before = await strip.getAttribute("style");
    await learner.page.mouse.move(frame.x + frame.width - 2, frame.y + frame.height - 2, { steps: 4 });
    await expect(veil).toHaveAttribute("data-veil", "whole");
    await expect(veil).toBeVisible();
    await expect.poll(() => strip.getAttribute("style")).not.toBe(before);
    const id = scope.id === "quizzes" ? "energy" : scope.pages[1]!;
    await learner.page.mouse.move(frame.x + frame.width - 2, frame.y + frame.height - 2, { steps: 4 });
    await expect(veil).toHaveAttribute("data-veil", "whole");
    await expect(veil).toBeVisible();
    await expect(pane(learner.page, id)).toHaveAttribute("inert", "");
    await learner.page.emulateMedia({ reducedMotion: "reduce" });
    await expect(root, "a device that asks for reduced motion gets no pan under the pointer").toHaveAttribute("data-pan", "none");
    await titleLink(learner.page, id).click();
    await expect(pane(learner.page, id)).toHaveAttribute("data-opened", "");
    await expect(pane(learner.page, id)).not.toHaveAttribute("inert", "");
    await expect.poll(() => new URL(learner.page.url()).hash).toBe(`#${id}`);
    await expect(screen(learner.page, "run")).toHaveCount(0);
  }
});

test("nested addresses preserve parents; Escape and up ascend one level and the trail supports back and forward", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "anonymous" }, true);
  await learner.page.goto("/#physics");
  await learner.page.reload();
  for (const id of ["quizzes", "energy", "physics"]) await expect(pane(learner.page, id)).toHaveAttribute("data-opened", "");
  await expect(way(learner.page, "back")).toHaveAttribute("aria-disabled", "true");
  await expect(way(learner.page, "up")).toHaveAttribute("aria-keyshortcuts", "Escape");
  await learner.page.keyboard.press("Escape");
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#energy");
  await expect(pane(learner.page, "physics")).toHaveAttribute("inert", "");
  await expect(titleLink(learner.page, "physics")).toBeFocused();
  await way(learner.page, "up").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#quizzes");
  await expect(titleLink(learner.page, "energy")).toBeFocused();
  await way(learner.page, "back").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#energy");
  await way(learner.page, "forward").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#quizzes");
  await learner.page.keyboard.press("Escape");
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("");
  await expect(titleLink(learner.page, "quizzes")).toBeFocused();
  await expect(way(learner.page, "up")).toHaveAttribute("aria-disabled", "true");
});

test("keyboard enters Energy and locked topic previews speak both languages without opening", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("de");
  await enter(learner, { kind: "anonymous" }, true);
  await showing(learner, "peak");
  const quizzes = titleLink(learner.page, "quizzes");
  for (let count = 0; count < 60 && !await quizzes.evaluate((node) => node === document.activeElement); count++) await learner.page.keyboard.press("Tab");
  await expect(quizzes).toBeFocused();
  await quizzes.press("Enter");
  await expect(layer(learner, "overlay").locator("[data-layered-card]")).toHaveCount(SCOPES[1]!.pages.length);
  const energy = titleLink(learner.page, "energy");
  for (let count = 0; count < 60 && !await energy.evaluate((node) => node === document.activeElement); count++) await learner.page.keyboard.press("Tab");
  await expect(energy).toBeFocused();
  await energy.press("Enter");
  await expect(layer(learner, "overlay").locator("[data-layered-card]")).toHaveCount(SCOPES[2]!.pages.length);
  const physics = titleLink(learner.page, "physics");
  for (let count = 0; count < 60 && !await physics.evaluate((node) => node === document.activeElement); count++) await learner.page.keyboard.press("Tab");
  await expect(physics).toBeFocused();
  await physics.press("Enter");
  await expect(pane(learner.page, "physics")).toHaveAttribute("data-opened", "");
  await learner.page.keyboard.press("Escape");
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#energy");
  await learner.page.keyboard.press("Escape");
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#quizzes");
  for (const topic of COURSE.topics.filter((topic) => topic.id !== "energy")) {
    const locked = card(learner.page, topic.id);
    const gate = locked.locator("[data-locked]");
    await expect(locked.getByRole("link")).toHaveCount(0);
    await expect(gate).toHaveCount(1);
    await expect(gate.getByRole("heading", { level: 2 })).toHaveText(topic.title.de);
    await expect(gate).toContainText("Noch nicht freigeschaltet");
    await gate.click();
    const placeholder = pane(learner.page, topic.id);
    await expect(learner.page.locator(`[data-layered-pane="${topic.id}"][data-opened]`)).toHaveCount(0);
    for (const id of topic.quizzes) await expect(placeholder).not.toContainText(QUIZZES.find(quiz => quiz.id === id)!.title.de);

    await learner.page.locator('nav button[lang="en"]').click();
    await expect(gate).toContainText("Not available yet");
    await expect(gate.getByRole("heading", { level: 2 })).toHaveText(topic.title.en);
    await expect(learner.page.locator(`[data-layered-pane="${topic.id}"][data-opened]`)).toHaveCount(0);
    for (const id of topic.quizzes) await expect(placeholder).not.toContainText(QUIZZES.find(quiz => quiz.id === id)!.title.en);
    await learner.page.locator('nav button[lang="de"]').click();
    await expect.poll(() => new URL(learner.page.url()).hash).toBe("#quizzes");
  }
});

test("locked topic addresses follow the hidden show argument", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "anonymous" }, true);
  await openGrid(learner, "quizzes");
  await learner.page.evaluate(() => { location.hash = "parametric"; });
  await expect(learner.page.locator('[data-layered-pane="parametric"][data-opened]')).toHaveCount(0);
  await expect(learner.page.locator('[data-course-grid="quizzes"][data-grid-active]')).toBeVisible();
  await expect(card(learner.page, "parametric")).toHaveCount(0);
  const url = new URL(learner.page.url());
  url.searchParams.set("show", "peak");
  await learner.page.goto(url.href);
  await expect(card(learner.page, "parametric").locator("[data-locked]")).toHaveCount(1);
  await expect(learner.page.locator('[data-layered-pane="parametric"][data-opened]')).toHaveCount(0);
  url.searchParams.set("show", "everything");
  await learner.page.goto(url.href);
  await expect(pane(learner.page, "parametric")).toHaveAttribute("data-opened", "");
  await expect(pane(learner.page, "parametric").locator("[data-course-locked]")).toHaveCount(0);
  url.searchParams.delete("show");
  await learner.page.goto(url.href);
  await expect(learner.page.locator('[data-layered-pane="parametric"][data-opened]')).toHaveCount(0);
});

test("the normal mode lists only what is unlocked, without locked tiles or holes", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "anonymous" }, true);
  await openGrid(learner, "quizzes");
  expect(await layer(learner, "overlay").locator("[data-layered-card]").evaluateAll((cards) => cards.map((node) => node.getAttribute("data-layered-card")))).toEqual(["energy"]);
  await expect(learner.page.locator("[data-locked]")).toHaveCount(0);
  await expect(learner.page.getByText(/not available yet/iu)).toHaveCount(0);
});

test("navbar keeps ordered ways and reaches the containing quiz from a run", { tag: "@hierarchy" }, async ({ device }) => {
  const learner = await device("en");
  await enter(learner, { kind: "anonymous" });
  const ways = ["overview", "back", "forward", "up"] as const;
  for (const name of ways) await expect(way(learner.page, name)).toHaveAttribute("aria-disabled", "true");
  const boxes = await Promise.all(ways.map((name) => boxOf(way(learner.page, name))));
  expect(boxes.map((box) => box.x)).toEqual([...boxes.map((box) => box.x)].sort((a, b) => a - b));
  await expect(learner.page.locator("nav [data-course-brand]")).toContainText(COURSE.title.en);
  await playQuiz(learner, "heating");
  await way(learner.page, "up").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#heating");
  await way(learner.page, "up").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("#energy");
  await way(learner.page, "overview").click();
  await expect.poll(() => new URL(learner.page.url()).hash).toBe("");
  await expect(activeOverview(learner.page)).toBeVisible();
});

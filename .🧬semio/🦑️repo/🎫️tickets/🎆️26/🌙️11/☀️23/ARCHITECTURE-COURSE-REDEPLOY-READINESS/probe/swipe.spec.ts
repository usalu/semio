import { enter, expect, test, touchSwipe, restingPage, activeOverview, handle } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/📚️course/🎭️e2e/🚶️learner/🟦️.ts";
test("swipe probe", async ({ device }) => {
  const ben = await device("de");
  await enter(ben, { kind: "pseudonym", handle: handle("Phone") }, true);
  await ben.page.evaluate(() => { window.location.hash = "quizzes"; });
  await expect(ben.page.locator('[data-course-grid="quizzes"][data-grid-active]')).toBeVisible();
  await expect.poll(() => restingPage(ben.page)).not.toBeNull();
  const dump = () => activeOverview(ben.page).evaluate((o) => ({ mode: o.getAttribute("data-mode"), cells: [...o.querySelectorAll<HTMLElement>(":scope > [data-layered-overlay] > [data-layered-cell]")].map((c) => [c.dataset.layeredCell, c.style.gridColumn, c.style.gridRow, Math.round(c.getBoundingClientRect().left), Math.round(c.getBoundingClientRect().top)]), strip: (o.querySelector("[data-layered-strip]") as HTMLElement | null)?.getAttribute("style") }));
  console.log("PROBE0", JSON.stringify(await dump()));
  await touchSwipe(ben.page, -225, 0);
  await ben.page.waitForTimeout(1500);
  console.log("PROBE1", JSON.stringify(await dump()), await restingPage(ben.page));
  await ben.page.screenshot({ path: import.meta.dirname + "/../🗑️generated/e2e/swipe1.png" });
});

import { canvasSelector, journey } from "./🐍️journey-lib.mjs";

await journey("narrow-toolbar-audit", async (page, { check, shot, context }) => {
  const metrics = await page.evaluate((selector) => {
    const canvas = document.querySelector(selector)?.getBoundingClientRect();
    const toolbar = document.querySelector('[data-ink-palette]')?.getBoundingClientRect();
    const controls = [...document.querySelectorAll('button, [role="button"], input, select, textarea')].filter((element) => {
      const rect = element.getBoundingClientRect();
      return rect.width && rect.height && getComputedStyle(element).visibility === "visible";
    }).map((element) => {
      const rect = element.getBoundingClientRect();
      return { label: element.getAttribute("aria-label") || element.getAttribute("title") || element.textContent?.trim(), x: rect.x, y: rect.y, width: rect.width, height: rect.height, html: element.outerHTML.slice(0, 180) };
    });
    return { viewport: innerWidth, scrollWidth: document.documentElement.scrollWidth, canvas: canvas && { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height }, toolbar: toolbar && { x: toolbar.x, y: toolbar.y, width: toolbar.width, height: toolbar.height }, controls };
  }, canvasSelector);
  check("320px page does not scroll sideways", metrics.scrollWidth <= 320, metrics);
  check("canvas stays visible at 320px", metrics.canvas?.width >= 280 && metrics.canvas?.height >= 400, metrics.canvas);
  check("visible controls have accessible names", metrics.controls.every((control) => control.label), metrics.controls.filter((control) => !control.label));
  check("toolbar is inside the viewport", metrics.toolbar && metrics.toolbar.x >= 0 && metrics.toolbar.x + metrics.toolbar.width <= 320, metrics.toolbar);
  await shot(page, "320px");
  await page.locator(canvasSelector).first().focus();
  await page.keyboard.press("F10");
  const first = await page.evaluate(() => ({ label: document.activeElement?.getAttribute("aria-label"), toolbar: Boolean(document.activeElement?.closest('[role="toolbar"]')) }));
  check("F10 focuses the toolbar", first.toolbar, first);
  await page.keyboard.press("ArrowRight");
  const second = await page.evaluate(() => ({ label: document.activeElement?.getAttribute("aria-label"), toolbar: Boolean(document.activeElement?.closest('[role="toolbar"]')) }));
  check("arrow key moves within the toolbar", second.toolbar && second.label !== first.label, { first, second });
  const traversed = [];
  for (let index = 0; index < 7; index++) {
    await page.keyboard.press("ArrowRight");
    traversed.push(await page.evaluate(() => {
      const element = document.activeElement, rect = element?.getBoundingClientRect();
      const scroller = element?.closest(".overflow-x-auto")?.getBoundingClientRect();
      return { label: element?.getAttribute("aria-label"), x: rect?.x, right: rect?.right, scroller: scroller && { x: scroller.x, right: scroller.right } };
    }));
  }
  check("keyboard focus scrolls toolbar tools into view", traversed.every((item) => item.x >= 0 && item.right <= 320 && (!item.scroller || item.x >= item.scroller.x - 1 && item.right <= item.scroller.right + 1)), traversed);
  const mask = await page.locator('[data-ink-palette] .overflow-x-auto').evaluate((element) => getComputedStyle(element).maskImage);
  check("toolbar focus is not faded by a mask", mask === "none", mask);
  await page.keyboard.press("Escape");
  check("Escape returns focus to canvas", await page.evaluate((selector) => Boolean(document.activeElement?.matches(selector)), canvasSelector));
  const scroll = page.locator('[data-ink-palette] .overflow-x-auto');
  await scroll.evaluate((element) => { element.scrollLeft = 0; });
  const box = await scroll.boundingBox();
  const before = await scroll.evaluate((element) => element.scrollLeft);
  const active = await page.locator('[data-ink-palette-tool][aria-pressed="true"]').getAttribute("data-ink-palette-tool");
  const cdp = await context.newCDPSession(page);
  const y = box.y + box.height / 2;
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: box.x + box.width - 15, y, id: 0 }] });
  for (let i = 1; i <= 8; i++) await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: box.x + box.width - 15 - i * 15, y, id: 0 }] });
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  await page.waitForTimeout(500);
  const after = await scroll.evaluate((element) => element.scrollLeft);
  check("touch swipe scrolls the narrow tool strip", after > before, { before, after });
  check("touch scrolling does not select a tool", await page.locator('[data-ink-palette-tool][aria-pressed="true"]').getAttribute("data-ink-palette-tool") === active);
}, { context: { viewport: { width: 320, height: 700 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 } });

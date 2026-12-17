import type { Page } from "playwright";

export async function awaitBeacon(page: Page, deadline: number): Promise<string | null> {
  while (Date.now() < deadline) {
    const beacon = await page.evaluate(() => {
      const data = document.documentElement.dataset;
      if (data.semioOsReady !== undefined) return `ready:${data.semioOsReady}`;
      if (data.semioOsError !== undefined) return `error:${data.semioOsError}`;
      if (data.semioOsNotFound !== undefined) return `not-found:${data.semioOsNotFound}`;
      return null;
    });
    if (beacon !== null) return beacon;
    await page.waitForTimeout(1000);
  }
  return null;
}

export async function dismissIntroduction(page: Page): Promise<void> {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    if ((await page.locator('[data-slot="introduction-veil"]').count()) === 0) return;
    const skip = page.locator('[data-slot="introduction-veil"] button', { hasText: /skip|überspringen/iu }).first();
    if ((await skip.count()) > 0) await skip.click({ force: true }).catch(() => undefined);
    else await page.keyboard.press("Escape").catch(() => undefined);
    await page.waitForTimeout(500);
  }
}

export async function click(page: Page, selector: string): Promise<string> {
  const locator = page.locator(selector).first();
  if ((await locator.count()) === 0) return "absent";
  return locator
    .click({ force: true, timeout: 8_000 })
    .then(() => "ok")
    .catch((error: unknown) => String(error).split("\n")[0]!.slice(0, 80));
}

/** 🫥️ Presses a row only after retiring the docked panels that geometrically cover its centre: a forced click on a
 * covered row answers the panel and still reports `ok`; the row is first centred in its scroll container, because Playwright scrolls an off-screen row only to the edge, where the footer tab strip covers it. */
export async function clickUncovered(page: Page, selector: string): Promise<string> {
  if ((await page.locator(selector).count()) === 0) return "absent";
  const covering = await page
    .locator(selector)
    .first()
    .evaluate((row) => {
      row.scrollIntoView({ block: "center", inline: "center" });
      const rect = row.getBoundingClientRect();
      if (rect.width === 0 || rect.height === 0) return [];
      const x = rect.left + rect.width / 2;
      const y = rect.top + rect.height / 2;
      const top = document.elementFromPoint(x, y);
      if (top === null || row === top || row.contains(top) || top.contains(row)) return [];
      const own = row.closest('[data-slot="panel"]');
      const hits = new Set<string>();
      for (const panel of document.querySelectorAll('[data-slot="panel"]')) {
        if (!(panel instanceof HTMLElement) || panel.offsetParent === null || panel === own) continue;
        const box = panel.getBoundingClientRect();
        if (box.left <= x && box.right >= x && box.top <= y && box.bottom >= y) hits.add(panel.id.replace(/^framework\.panelTab\./u, ""));
      }
      return [...hits];
    })
    .catch(() => [] as string[]);
  if (covering.length > 0) {
    for (const panel of covering) await click(page, `[data-slot="panel-tab-button"][id="${panel}"], [id="${panel}"]`);
    await page.waitForTimeout(1_200);
  }
  return click(page, selector);
}

/** 🎛️ Unfolds the Actions rail of every folded engagement chip until the pane lists rows (polled, never slept through). */
export async function unfoldActionsRail(page: Page, budgetMs = 25_000): Promise<number> {
  const railRowCount = (): Promise<number> =>
    page.evaluate(() => [...new Set([...document.querySelectorAll('[data-slot="window-action-pane"] [id^="action."]')].map((element) => element.id))].filter((id) => !id.startsWith("action.category.") && !/\.arg\./u.test(id)).length);
  const foldedToggleIds = (): Promise<string[]> => page.evaluate(() => [...document.querySelectorAll('[id$=".engagement.toggle"]')].filter((toggle) => toggle.closest('[data-folded="true"]') !== null).map((toggle) => toggle.id));
  const clicked = new Set<string>();
  const deadline = Date.now() + budgetMs;
  const chipDeadline = Math.min(deadline, Date.now() + 15_000);
  while (Date.now() < chipDeadline && (await page.locator('[id$=".engagement.toggle"]').count()) === 0) await page.waitForTimeout(500);
  await page.waitForTimeout(2_500);
  let rows = await railRowCount();
  while (rows === 0 && Date.now() < deadline) {
    for (const id of await foldedToggleIds()) {
      clicked.add(id);
      await clickUncovered(page, `[id="${id}"]`);
    }
    await page.waitForTimeout(700);
    rows = await railRowCount();
  }
  await page.waitForTimeout(800);
  return clicked.size;
}

/** 🎛️ Opens the footer Command panel's category tab that lists `verbId` and presses its row: a command row is addressed `command.<owner key>.<verb>` and lives in its category tab, not in a window's Actions pane; the tabs are tried in order until the row is present. */
export async function clickCommandRow(page: Page, verbId: string): Promise<string> {
  const row = `[id^="command."][id$=".${verbId}"]:not([id^="command.category."])`;
  if ((await page.locator(row).count()) === 0) {
    if ((await page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])').count()) === 0) await click(page, '[id="framework.category.command"]');
    await page.waitForTimeout(400);
    const tabs = await page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])').evaluateAll((elements) => elements.map((element) => element.id));
    for (const tab of tabs) {
      if ((await page.locator(row).count()) > 0) break;
      await click(page, `[id="${tab}"]`);
      await page.waitForTimeout(300);
    }
  }
  return clickUncovered(page, row);
}

/** 🇩🇪️ Seats the shell locale through the Settings surface's own language control and reports what it reached. */
export async function seatLocale(page: Page, wanted: string): Promise<string> {
  if(wanted!=="en"&&wanted!=="de")throw new Error("locale seating requires en or de");
  if ((await clickUncovered(page, '[id="os.openSettings"], [id="framework.settings"], [data-slot="navbar"] [id*="settings" i], button:has-text("Settings"), button:has-text("Einstellungen")')) === "absent") return `${wanted}:no-settings-control`;
  await page.waitForTimeout(3_000);
  const language = page.locator('[role="tab"], [role="button"], button').filter({ hasText: /language|sprache/iu }).first();
  if ((await language.count()) > 0) {
    await language.click({ force: true }).catch(() => undefined);
    await page.waitForTimeout(2_000);
  }
  const control = page.locator('select, [role="combobox"]').filter({ hasText: /english|englisch|deutsch|german/iu }).first();
  if ((await control.count()) === 0) return `${wanted}:no-language-control`;
  if ((await control.evaluate((element) => element.tagName.toLowerCase())) === "select") await control.selectOption(wanted);
  else {
    await control.click({ force: true });
    await page.waitForTimeout(800);
    await page.locator('[role="option"]').filter({ hasText: wanted==="en"?/english|englisch/iu:/deutsch|german/iu }).first().click({ force: true });
  }
  await page.waitForTimeout(6_000);
  await page.keyboard.press("Escape").catch(() => undefined);
  await page.waitForTimeout(2_000);
  return `${wanted}=${(await page.evaluate(() => document.documentElement.lang || null)) ?? "unreported"}`;
}

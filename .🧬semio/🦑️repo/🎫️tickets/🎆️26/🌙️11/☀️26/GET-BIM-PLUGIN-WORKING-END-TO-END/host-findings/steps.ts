export async function boot({ page, shot, log }: any) {
  await shot("boot");
  log(await page.evaluate(() => ({
    ids: [...document.querySelectorAll("[id]")].map((e) => e.id).filter((id) => /utility|actions|navbar|example|search|panel/i.test(id)).slice(0, 80),
    placeholders: [...document.querySelectorAll("input,textarea")].map((e: any) => [e.id, e.placeholder, e.getAttribute("aria-label")]),
  })));
}

export async function actions({ page, shot, log }: any) {
  await page.getByText("Actions", { exact: true }).nth(1).click();
  await page.waitForTimeout(1500);
  await shot("actions");
  const inputs = () => page.evaluate(() => [...document.querySelectorAll("input,textarea,[role=combobox]")].map((e: any) => ({ id: e.id, tag: e.tagName, ph: e.placeholder, label: e.getAttribute("aria-label"), value: e.value, html: e.outerHTML.slice(0, 200) })));
  log(await inputs());
  log("focus", await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 160)));
  await page.keyboard.type("storey", { delay: 60 });
  await page.waitForTimeout(1500);
  await shot("actions-typed");
  log("after typing", await inputs());
  log("focus", await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 160)));
}

export async function search({ page, shot, log }: any) {
  await page.getByText("Actions", { exact: true }).nth(1).click();
  await page.waitForTimeout(1000);
  const field = page.locator('[data-slot="tree-search"] input').first();
  await field.click();
  for (const query of ["create", "zzz"]) {
    await field.fill("");
    await page.keyboard.type(query, { delay: 60 });
    await page.waitForTimeout(800);
    log(query, await page.evaluate(() => ({ status: document.querySelector('[data-slot="tree-search-status"]')?.textContent, rows: [...document.querySelectorAll('[role=treeitem]')].map((row) => row.textContent?.slice(0, 30)).slice(0, 8) })));
    await shot("search-" + query);
  }
}

export async function hint({ page, log }: any) {
  await page.getByText("Actions", { exact: true }).nth(1).click();
  for (const ms of [300, 3000]) {
    await page.waitForTimeout(ms);
    log(ms, await page.evaluate(() => (document.querySelector('[data-slot="tree-search"] input') as any)?.placeholder));
  }
}

export async function notice({ page, shot, log }: any) {
  const toasts = () => page.evaluate(() => [...document.querySelectorAll('[role=status],[role=alert],[data-slot*=toast],[data-slot*=notif]')].filter((e: any) => e.textContent?.trim()).map((e: any) => { const s = getComputedStyle(e); const r = e.getBoundingClientRect(); return { slot: e.dataset.slot, role: e.getAttribute("role"), live: e.getAttribute("aria-live"), text: e.textContent.slice(0, 90), color: s.color, bg: s.backgroundColor, box: [r.x, r.y, r.width, r.height].map(Math.round), cls: String(e.className).slice(0, 160), html: e.outerHTML.slice(0, 300) }; }));
  await page.locator('[data-slot="canvas"], canvas').first().click({ position: { x: 200, y: 400 } }).catch(() => {});
  await page.keyboard.press("w");
  await page.waitForTimeout(800);
  await page.mouse.click(200, 500);
  for (const ms of [150, 700, 2500]) {
    await page.waitForTimeout(ms);
    log("t+" + ms, await toasts());
    await shot("notice-" + ms);
  }
}

export async function refusal({ page, shot, log }: any) {
  const read = () => page.evaluate(() => [...document.querySelectorAll("[data-semio-transient-notice]")].map((e: any) => { const s = getComputedStyle(e); const r = e.getBoundingClientRect(); return { role: e.getAttribute("role"), text: e.textContent.slice(0, 160), color: s.color, bg: s.backgroundColor, box: [r.x, r.y, r.width, r.height].map(Math.round) }; }));
  log("light", await read());
  await shot("refusal-light");
  await page.emulateMedia({ colorScheme: "dark" });
  await page.waitForTimeout(800);
  log("dark", await read());
  log("theme", await page.evaluate(() => document.documentElement.className + " " + JSON.stringify(document.documentElement.dataset)));
  await shot("refusal-dark");
}

export async function escape({ page, shot, log }: any) {
  page.on("console", (message: any) => { if (/input #|escape|abort|gesture|armUtility|Escape/i.test(message.text())) log("console", message.text().slice(0, 200)); });
  const state = async (name: string) => log(name, await page.evaluate(() => ({ focus: document.activeElement?.outerHTML.slice(0, 120), tool: [...document.querySelectorAll('[data-slot="window-tool-announcement"]')].map((e) => e.textContent).filter(Boolean), pressed: [...document.querySelectorAll('[aria-pressed="true"]')].map((e) => e.id).slice(0, 6) })));
  await page.mouse.click(225, 600);
  await page.keyboard.press("w");
  await page.waitForTimeout(1500);
  await state("armed");
  await page.mouse.click(120, 500);
  await page.mouse.move(300, 500);
  await page.waitForTimeout(1500);
  await state("started");
  await shot("escape-started");
  for (const n of [1, 2, 3]) {
    await page.keyboard.press("Escape");
    await page.waitForTimeout(1500);
    await state("escape " + n);
  }
  await shot("escape-end");
}

export async function panel({ page, shot, log }: any) {
  await page.locator('[id="framework.panel.inspection"]').first().click({ timeout: 8000 }).catch(async () => { await page.getByText("Inspection", { exact: true }).first().click(); });
  await page.waitForTimeout(2500);
  await shot("panel");
  log(await page.evaluate(() => [...document.querySelectorAll('[data-slot="panel"], [data-slot="panel-content"], [role=tablist], [data-slot="window-controls-anchor"], [data-slot="window-title"]')].map((e: any) => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return [e.dataset.slot ?? e.getAttribute("role"), Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height), s.zIndex, s.backgroundColor, String(e.textContent).slice(0, 40)]; })));
  log(await page.evaluate(() => { const hit = (x: number, y: number) => { const e = document.elementFromPoint(x, y) as HTMLElement; const chain: string[] = []; let n: HTMLElement | null = e; for (let i = 0; n && i < 14; i++, n = n.parentElement) { const s = getComputedStyle(n); if (n.dataset.slot || s.zIndex !== "auto") chain.push(`${n.dataset.slot ?? n.tagName}:z=${s.zIndex}:bg=${s.backgroundColor}`); } return chain.join(" < "); }; return [hit(1200, 42), hit(1400, 42), hit(1400, 300)]; }));
}

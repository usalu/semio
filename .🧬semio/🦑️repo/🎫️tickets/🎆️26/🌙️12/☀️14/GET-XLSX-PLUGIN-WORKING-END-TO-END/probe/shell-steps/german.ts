/** 🇩🇪️ German texts at this width: what is cut or runs over, in the page, the menus and the panes of the grid. */
export default async (j: any) => {
  const parts: string[] = [];
  const cut = (where: string) => j.page.evaluate((where: string) => {
    const found: string[] = [];
    for (const e of document.querySelectorAll("button, [role=tab], [role=menuitem], label, summary, h1, h2, p, [role=status], [role=alert], [role=option]")) {
      const b = e.getBoundingClientRect(); if (!b.width || !b.height || e.closest("[role=gridcell], .sr-only")) continue;
      const s = getComputedStyle(e), text = (e.textContent ?? "").trim(); if (!text) continue;
      if (e.scrollWidth > e.clientWidth + 2 && s.overflowX !== "auto" && s.overflowX !== "scroll" && s.display !== "inline") found.push(`"${text.slice(0, 40)}" ${e.clientWidth}<${e.scrollWidth} ${s.overflowX}${s.textOverflow === "ellipsis" ? " …" : ""}${e.closest("[title]") ? " title" : ""}`);
      else if (b.right > innerWidth + 1 && !e.closest('[class*="overflow-x-auto"], [class*="overflow-auto"], [data-slot="mode-dock-tab-strip"]')) found.push(`"${text.slice(0, 40)}" ends at ${Math.round(b.right)} of ${innerWidth}`);
    }
    return `== ${where}: ${[...new Set(found)].join("; ") || "nothing cut"}`;
  }, where);
  parts.push(`lang ${await j.page.evaluate(() => document.documentElement.lang)}`, await cut("page"));
  const chips = j.page.locator('[data-slot="window"]').filter({ has: j.page.locator("[data-cell-grid]") }).locator('[data-slot="window-pane-chrome-toggle"]');
  for (let index = 0; index < await chips.count(); index += 1) { if (await chips.nth(index).isDisabled()) continue; await chips.nth(index).click({ force: true }); await j.page.waitForTimeout(700); parts.push(await cut(`pane ${index}`)); await j.shot(`de-pane-${index}`); await chips.nth(index).click({ force: true }); await j.page.waitForTimeout(400); }
  const english = await j.page.evaluate(() => [...new Set([...document.querySelectorAll("button, [role=tab], label, summary, [aria-label], [title]")].flatMap((e) => [e.getAttribute("aria-label"), e.getAttribute("title"), e.children.length ? null : e.textContent]).filter((t): t is string => !!t && /\b(the|and|Open|Close|Save|Column|Row|Window|Options|Actions|Show|Hide|More|Remove|Selected|Sheet)\b/u.test(t)).map((t) => t.trim().slice(0, 50)))].join("; "));
  parts.push(`English words on the German page: ${english || "none"}`);
  return parts.join("\n");
};

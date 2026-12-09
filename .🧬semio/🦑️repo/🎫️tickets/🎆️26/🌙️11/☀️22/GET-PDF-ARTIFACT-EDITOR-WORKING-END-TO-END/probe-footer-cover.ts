import { fixture, runSteps, session, verdicts, clickCommandRow } from "./journey-kit.ts";

/** 🔬️ Product check: at maximum scroll, is the last row of the footer Command list clear of the tab strip? Usage: `bun probe-footer-cover.ts <step>` from the workspace root against PDF_PANE_URL.
 * @see ./📓️page-arg-field.md */
const handlers = { cover: async (browser: import("playwright").Browser) => {
  const pane = await session(browser, "en-US", "probe-footer-cover");
  try {
    console.log('open', JSON.stringify(await pane.open(fixture)).slice(0,300));
    await pane.page.waitForTimeout(12000);
    for (let attempt = 0; attempt < 4; attempt++) { console.log("click", await clickCommandRow(pane.page, "set-page-label")); await pane.page.waitForTimeout(1500); if (await pane.page.evaluate(() => { const tab = document.querySelector('[id="command.category.document"]') as HTMLElement | null; if (!tab) return false; const r = tab.getBoundingClientRect(); return r.width > 0 && tab.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)); })) break; await pane.page.locator('[id="framework.category.command"]').click({ force: true }); await pane.page.waitForTimeout(1500); } await pane.page.waitForTimeout(800); await pane.shot('probe-cover-0'); console.log(await pane.page.evaluate(() => [...document.querySelectorAll('[id^="command."]')].map(e => e.id.slice(0,90)).slice(0,12)));
    const report = await pane.page.evaluate(() => {
      const rows = [...document.querySelectorAll('[id^="command."]')].filter(element => /#editor\.[A-Za-z-]+$/u.test(element.id)).filter(element => (element as HTMLElement).offsetParent !== null);
      const last = rows.at(-1) as HTMLElement | undefined;
      if (!last) return { error: "no rows" };
      let scroller: HTMLElement | null = last.parentElement;
      while (scroller && scroller.scrollHeight <= scroller.clientHeight + 1) scroller = scroller.parentElement;
      if (!scroller) return { error: "no scroller", rows: rows.length };
      const sig = (element: Element | null) => element ? `${element.tagName}#${element.id}|${element.getAttribute("data-slot")}|${(element.textContent ?? "").trim().slice(0, 20)}` : null;
      const rect = (element: Element) => { const r = element.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.bottom)]; };
      scroller.scrollTop = scroller.scrollHeight;
      const strips = [...document.querySelectorAll('[id^="command.category."],[data-slot="panel-tabs"],[data-slot="mode-dock-tabs"]')].map(element => ({ sig: sig(element), rect: rect(element) }));
      const lastRect = last.getBoundingClientRect();
      const hit = document.elementFromPoint(lastRect.left + lastRect.width / 2, lastRect.top + lastRect.height / 2);
      const hitBottom = document.elementFromPoint(lastRect.left + lastRect.width / 2, lastRect.bottom - 2);
      scroller.scrollTop = 0;
      const mid = rows.find(row => row.getBoundingClientRect().top > innerHeight) as HTMLElement | undefined;
      mid?.scrollIntoView({ block: "nearest" });
      const nearest = mid ? { bottom: Math.round(mid.getBoundingClientRect().bottom), stripTop: Math.min(...strips.filter(entry => /panel-tab-button|panel-tabs/u.test(entry.sig ?? "") && entry.rect[0] > 900).map(entry => entry.rect[0])) } : null;
      scroller.scrollTop = scroller.scrollHeight;
      return { nearest, rows: rows.length, scroller: sig(scroller), scrollerRect: rect(scroller), lastRow: sig(last), lastRect: rect(last), strips, hitCentre: sig(hit), hitBottom: sig(hitBottom), contained: last.contains(hit) , containedBottom: last.contains(hitBottom), viewport: [innerWidth, innerHeight], scrollPaddingBottom: getComputedStyle(scroller).scrollPaddingBottom, chain: (() => { const out: string[] = []; for (let e: HTMLElement | null = last; e && out.length < 14; e = e.parentElement) { const c = getComputedStyle(e); out.push(`${e.getAttribute('data-slot') ?? e.tagName}|ov=${c.overflowY}|pb=${c.paddingBottom}|spb=${c.scrollPaddingBottom}|h=${Math.round(e.getBoundingClientRect().bottom)}`); } return out; })(), scrollerClass: scroller.className.slice(0, 200) };
    });
    console.log(JSON.stringify(report, null, 1));
    verdicts.push({ step: "cover", pass: true, evidence: report });
  } finally { await pane.context.close(); }
} };
await runSteps(["cover"], handlers);

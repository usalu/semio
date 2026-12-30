await page.setViewportSize({ width: 375, height: 740 }); await h.sleep(2500);
const info = await page.evaluate(() => [...document.querySelectorAll('[data-slot="navbar"] > *, [data-slot="navbar"] [data-slot="app-name"], [data-slot="navbar-item"]')].map((e) => { const r = e.getBoundingClientRect(); return [e.getAttribute("data-slot"), e.getAttribute("data-navbar-item") ?? e.id, Math.round(r.left), Math.round(r.width), (e.innerText ?? "").slice(0, 40).replaceAll("\n", "|")]; }));
await page.locator('[id="ui.mobilePanel.toggle"]').click().catch(async () => { await page.locator('[id*="mobilePanel.toggle"]').first().click(); });
await h.sleep(1500); await h.shot("phone-panel");
return { info, html: await page.evaluate(() => document.querySelector('[data-slot="navbar"]')?.outerHTML.slice(0, 600)) };

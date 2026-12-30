import { join } from "node:path";
import { firstPaperBounds, fixtures, runSteps, session } from "./journey-kit.ts";

/** 🔬️ Prints the canvases of the open experience fixture, the scheme colours, and the phone layout. */
await runSteps(["probe"], {
  probe: async browser => {
    const file = join(fixtures, "experience", "experience.pdf");
    const pane = await session(browser, "en-US", "experience-probe");
    const page = pane.page, log = (label: string, value: unknown) => console.log(label, JSON.stringify(value));
    await pane.open(file);
    await page.waitForTimeout(4000);
    log("canvases", await page.locator("canvas").evaluateAll(nodes => nodes.map(node => { const r = node.getBoundingClientRect(); return [(node as HTMLCanvasElement).width, (node as HTMLCanvasElement).height, Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height), node.closest(".semio-canvas-2d-host") !== null]; })));
    for (const [index, canvas] of (await page.locator(".semio-canvas-2d-host canvas").all()).entries()) log(`paper ${index}`, await canvas.evaluate(firstPaperBounds));
    log("shows", await pane.shows("Alpha body", 10_000));
    log("layer text", (await pane.pageText()).slice(0, 300));
    await page.evaluate(() => new MutationObserver(records => { for (const node of records.flatMap(record => [...record.addedNodes])) if (node instanceof HTMLIFrameElement) console.log("IFRAME", node.outerHTML.slice(0, 120)); }).observe(document.body, { childList: true, subtree: true }));
    page.on("console", message => { if (/IFRAME|print/iu.test(message.text())) console.log("console", message.text().slice(0, 300)); });
    log("print", await pane.press("print-document").catch(error => String(error).slice(0, 300)));
    await page.waitForTimeout(15_000);
    log("notices", (await pane.notices()).slice(-3));
    await pane.shot("print");
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForTimeout(3000);
    for (const [name, label] of [["actions", /^Actions$/u], ["more", /^More$/u], ["panel", /^Panel$/u]] as const) {
      await page.getByRole("button", { name: label }).first().click({ timeout: 5000 }).catch(error => log(name, String(error).slice(0, 160)));
      await page.waitForTimeout(1500);
      await pane.shot(`phone-${name}`);
      log(name, await page.evaluate(() => [...document.querySelectorAll('button, [role="menuitem"], [role="treeitem"], [role="tab"]')].filter(node => node.getBoundingClientRect().width > 0).map(node => (node.getAttribute("aria-label") ?? node.textContent ?? "").trim().slice(0, 24)).filter(Boolean).slice(0, 60)));
      await page.keyboard.press("Escape");
      await page.waitForTimeout(500);
    }
    await pane.close();
  },
});

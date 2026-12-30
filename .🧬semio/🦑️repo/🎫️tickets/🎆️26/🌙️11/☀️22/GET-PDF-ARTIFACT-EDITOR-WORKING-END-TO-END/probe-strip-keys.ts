import { fixture, oracle, runSteps, session } from "./journey-kit.ts";

/** 🔬️ Prints what ArrowLeft and a thumbnail drag do in the Pages strip of the two-page fixture, and the rows of the Details window. */
await runSteps(["probe"], {
  probe: async browser => {
    const pane = await session(browser, "en-US", "strip-keys");
    const page = pane.page, log = (label: string, value: unknown = "") => console.log(label, typeof value === "string" ? value : JSON.stringify(value));
    await pane.open(fixture);
    await page.waitForTimeout(4000);
    await pane.insertText("Move Marker", "2");
    const strip = page.getByRole("tree").filter({ has: page.locator(`[id*="pdf.thumbnails\\"]/"]`) }).first();
    const rows = strip.getByRole("treeitem", { name: /^Page \d \/ 2/u });
    const shape = () => strip.evaluate(node => [...node.querySelectorAll('[role="treeitem"]')].map(row => ({ name: (row.getAttribute("aria-label") ?? row.textContent ?? "").trim().slice(0, 30), expanded: row.getAttribute("aria-expanded"), selected: row.getAttribute("aria-selected"), box: (({ y, height }) => [Math.round(y), Math.round(height)])(row.getBoundingClientRect()), handles: row.querySelectorAll('[data-slot="drag-handle"]').length })));
    log("rows", await shape());
    await rows.nth(1).focus();
    await page.keyboard.press("Enter");
    await strip.getByRole("treeitem", { name: /^Page 2 \/ 2 \(\d+x\d+\): Selected$/u }).waitFor({ state: "visible", timeout: 15_000 });
    await page.waitForTimeout(2000);
    await rows.nth(1).focus();
    log("focused", await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 300)));
    await page.keyboard.press("ArrowLeft");
    await page.waitForTimeout(1000);
    log("after ArrowLeft", await shape());
    log("row html", (await rows.nth(1).evaluate(node => node.outerHTML)).replace(/ class="[^"]*"/gu, "").slice(0, 1800));
    const order = async (name: string) => { const file = await pane.save(`${name}.pdf`); log(name, { second: oracle("thumbnail", file.path, "Move Marker", "2").ok, first: oracle("thumbnail", file.path, "Move Marker", "1").ok, navigator: await page.evaluate(() => document.body.innerText.match(/\b\d\s+of\s+\d\b/u)?.[0]) }); };
    await order("before-drag");
    await page.waitForTimeout(12_000);
    await pane.shot("after-save");
    log("row1 text", await rows.nth(0).evaluate(node => { const r = node.getBoundingClientRect(); return { r: [r.x, r.y, r.width, r.height], hit: document.elementFromPoint(60, r.y + 6)?.outerHTML.slice(0, 160), text: (node.textContent ?? "").slice(0, 60) }; }));
    await page.evaluate(() => { const seen: string[] = ((window as unknown as { __drag: string[] }).__drag = []); for (const type of ["dragstart", "dragenter", "drop", "dragend"]) document.addEventListener(type, event => { seen.push(`${type} ${(event.target as HTMLElement).closest?.('[role="treeitem"]')?.getAttribute("aria-label")} ${[...((event as DragEvent).dataTransfer?.types ?? [])].join(",")}`); }, true); });
    const rail = page.locator('[data-slot="window-body"]').filter({ has: strip }).locator(':scope > [data-slot="window-engagement-overlay"]:not([data-folded="true"]) [id$=".engagement.toggle"]');
    log("rail open", String(await rail.isVisible()));
    if (await rail.isVisible()) await rail.click();
    await page.waitForTimeout(500);
    await pane.shot("drag-ready");
    await rows.nth(1).hover();
    const box = (await rows.nth(1).locator('[data-drag-role="transfer"]').first().boundingBox())!, to = (await rows.nth(0).boundingBox())!;
    await page.mouse.move(box.x + 6, box.y + 6);
    await page.mouse.down();
    await page.waitForTimeout(400);
    log("armed", await rows.nth(1).getAttribute("draggable"));
    for (const step of [1, 2, 3, 4, 5]) { await page.mouse.move(box.x + 6 + (60 - box.x - 6) * step / 5, box.y + 6 + (to.y + 6 - box.y - 6) * step / 5, { steps: 4 }); await page.waitForTimeout(100); }
    await pane.shot("drag-over");
    log("row1 state", await rows.nth(0).evaluate(node => { const chain: string[] = []; for (let at: Element | null = node; at; at = at.parentElement) { const style = getComputedStyle(at); if (style.pointerEvents === "none" || at.hasAttribute("inert") || at.getAttribute("aria-busy") === "true") chain.push(`${at.tagName} ${at.getAttribute("data-slot")} pe=${style.pointerEvents} inert=${at.hasAttribute("inert")} busy=${at.getAttribute("aria-busy")}`); } return { ghost: node.closest("[data-ghost]")?.getAttribute("data-ghost") ?? null, opacity: getComputedStyle(node).opacity, own: [...node.attributes].filter(a => a.name.startsWith("data-") || a.name === "draggable").map(a => `${a.name}=${a.value.slice(0, 30)}`).join(" "), blocked: chain }; }));
    log("under pointer", await page.evaluate(y => ({ stack: document.elementsFromPoint(60, y).slice(0, 4).map(node => node.outerHTML.replace(/ (?:class|style)="[^"]*"/gu, "").slice(0, 220)), rows: [...document.querySelectorAll('[role="treeitem"][aria-label*="/ 2"]')].map(row => { const r = row.getBoundingClientRect(); return [row.getAttribute("aria-label"), Math.round(r.y), Math.round(r.height), getComputedStyle(row).visibility]; }) }), to.y + 6));
    await page.mouse.up();
    await page.waitForTimeout(5000);
    log("events", await page.evaluate(() => (window as unknown as { __drag: string[] }).__drag.filter((line, index, all) => all.indexOf(line) === index)));
    await pane.shot("drag-after");
    await order("after-drag");
    await pane.showTab("s.stdio.window.snapshot-details");
    await page.waitForTimeout(3000);
    const window_ = page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]').first();
    const listed = () => window_.evaluate(node => [...node.querySelectorAll('[role="treeitem"]')].map(row => `${(row.getAttribute("aria-label") ?? row.textContent ?? "").slice(0, 24)}@${Math.round(row.getBoundingClientRect().y)}`));
    log("details", await listed());
    const area = (await window_.boundingBox())!;
    for (let turn = 0; turn < 8; turn++) { await page.mouse.move(area.x + 100, area.y + 200); await page.mouse.wheel(0, 600); await page.waitForTimeout(700); }
    log("details scrolled", await listed());
    await pane.shot("details-scrolled");
    log("faults", pane.faults.filter(f => !f.includes("DEBUGREFUSE")));
    await pane.close();
  },
});

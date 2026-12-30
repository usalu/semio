import { fixture, runSteps, session } from "./journey-kit.ts";
await runSteps(["twice"], {
  twice: async browser => {
    const pane = await session(browser, "en-US", "twice");
    const page = pane.page, log = (label: string, value: unknown = "") => console.log(label, JSON.stringify(value));
    await page.waitForTimeout(2000);
    await page.emulateMedia({ colorScheme: "dark" });
    await pane.insertText("Drag me", "1");
    await page.waitForTimeout(2000);
    const fields = () => page.evaluate(() => Object.fromEntries([...document.querySelectorAll('[id*="pdf.object\\"]/pdf-object"]')].filter(e => e.tagName === "INPUT").map(e => [e.id.split("pdf-object-").at(-1), (e as HTMLInputElement).value])));
    const canvas = page.locator(".semio-canvas-2d-host canvas").first();
    const paper = () => canvas.evaluate(node => { const c = node as HTMLCanvasElement, x = c.getContext("2d")!, r = c.getBoundingClientRect(); const data = x.getImageData(0, 0, c.width, c.height).data; let l = c.width, t = c.height, rr = 0; for (let y = 0; y < c.height; y += 2) for (let px = 0; px < c.width; px += 2) { const i = (y * c.width + px) * 4; if (data[i] === 255 && data[i + 1] === 255 && data[i + 2] === 255) { if (px < l) l = px; if (px > rr) rr = px; if (y < t) t = y; } } return { left: r.left + l * r.width / c.width, top: r.top + t * r.height / c.height, width: (rr - l) * r.width / c.width }; });
    await page.keyboard.press("Escape");
    await page.waitForTimeout(4000);
    await pane.shot("twice-before");
    log("paper", await paper());
    let current = { x: 72, y: 700 };
    for (const [index, [dx, dy]] of [[40, 130], [30, 60], [-20, -40]].entries()) {
      const p = await paper(), z = p.width / 612;
      const from = { x: p.left + (current.x + 12) * z, y: p.top + (792 - current.y - 4) * z };
      await page.mouse.click(from.x, from.y);
      await page.waitForTimeout(2000);
      log(`before drag ${index}`, await fields());
      await page.mouse.move(from.x, from.y);
      await page.mouse.down();
      await page.mouse.move(from.x + dx! * z, from.y + dy! * z, { steps: 12 });
      await page.mouse.up();
      await page.waitForTimeout(3500);
      const after = await fields();
      log(`after drag ${index}`, after);
      current = { x: Number(after.x ?? current.x), y: Number(after.y ?? current.y) };
      await pane.save(`twice-${index}.pdf`);
    }
    await pane.shot("twice-after");
    const rise = page.locator('[id$="pdf.object\\"]/pdf-object-rise"]').first();
    await rise.fill("0"); await rise.press("Enter"); await page.waitForTimeout(3000);
    log("after rise 0", await fields());
    await pane.shot("twice-rise-zero");
    await pane.save("twice-rise-zero.pdf");
    log("faults", pane.faults.filter(f => !f.includes("DEBUGREFUSE")));
    await pane.close();
  },
});

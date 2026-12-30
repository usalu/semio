import { join } from "node:path";
import { fixtures, runSteps, session } from "./journey-kit.ts";

/** 🔬️ Prints what Print does on the experience fixture and what the Text layer lists after unlocking its protected copy. */
await runSteps(["probe"], {
  probe: async browser => {
    for (const name of ["experience"]) {
      const pane = await session(browser, "en-US", name);
      const page = pane.page, log = (label: string, value: unknown) => console.log(name, label, JSON.stringify(value));
      const messages: string[] = [];
      page.on("console", message => messages.push(`${message.type()}: ${message.text().slice(0, 220)}`));
      await pane.open(join(fixtures, "experience", `${name}.pdf`));
      if (name === "experience-locked") {
        const secret = page.locator('input[name="secret"][type="password"]');
        await secret.waitFor({ state: "visible", timeout: 60_000 });
        await secret.fill("user");
        await secret.press("Enter");
      }
      await page.waitForTimeout(8000);
      await pane.showTab("pdf.text-layer");
      await page.waitForTimeout(3000);
      log("layer", (await pane.pageText()).slice(0, 300));
      await pane.shot(`${name}-layer`);
      await page.evaluate(() => { const seen: string[] = ((window as unknown as { __frames: string[] }).__frames = []); new MutationObserver(records => { for (const node of records.flatMap(record => [...record.addedNodes])) if (node instanceof HTMLIFrameElement) seen.push(node.outerHTML.slice(0, 100)); }).observe(document.documentElement, { childList: true, subtree: true }); });
      messages.length = 0;
      log("print", await pane.act("print-document", { extra: "" }).catch(error => String(error).slice(0, 300)));
      await page.waitForTimeout(20_000);
      await pane.shot(`${name}-print`);
      log("frames", await page.evaluate(() => (window as unknown as { __frames: string[] }).__frames));
      log("console", messages.filter(line => !line.includes("DEBUGREFUSE")).slice(0, 8));
      await pane.close();
    }
  },
});

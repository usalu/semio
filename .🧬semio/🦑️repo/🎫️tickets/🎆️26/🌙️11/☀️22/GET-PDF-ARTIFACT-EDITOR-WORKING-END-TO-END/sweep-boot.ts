import type { Browser } from "playwright";
import { consoleVerdict, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🚀️ The first look at a build: the pane becomes ready without a panic, shows an empty PDF 1.7 editor with a painted page, offers only PDF to open and no viewer.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [en de]` from the repo root. */
async function boot(browser: Browser, language: "en" | "de") {
  const started = performance.now();
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `boot-${language}`);
  try {
    const readyMs = Math.round(performance.now() - started);
    await pane.page.waitForTimeout(10_000);
    const painted = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
      const canvas = node as HTMLCanvasElement;
      return canvas.getContext("2d")!.getImageData(canvas.width >> 1, canvas.height >> 1, 1, 1).data[3] === 255;
    }).catch(() => false);
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }).catch(() => null), pane.press("openArtifactFile")]);
    const accept = chooser ? await chooser.element().getAttribute("accept") : null;
    const viewer = await pane.page.locator('[id="playground.navbar.roles.viewer"]').count();
    const panics = pane.faults.filter(fault => /pageerror|panicked|unreachable|actor-poll\.terminal/u.test(fault));
    await pane.shot(`${language}-boot`);
    verdicts.push({ step: `${language}: the editor boots without a panic and paints a page`, pass: panics.length === 0 && painted, evidence: { readyMs, painted, panics: panics.slice(0, 6) } });
    verdicts.push({ step: `${language}: Open offers only PDF and there is no viewer`, pass: accept !== null && /pdf/iu.test(accept) && accept.split(",").every(entry => /pdf/iu.test(entry)) && viewer === 0, evidence: { accept, viewer } });
    console.log(`TIMING boot-${language} ${JSON.stringify({ readyMs })}`);
    consoleVerdict(`${language} boot`, pane);
  } finally { await pane.context.close(); }
}

await runSteps(["en", "de"], { en: browser => boot(browser, "en"), de: browser => boot(browser, "de") });

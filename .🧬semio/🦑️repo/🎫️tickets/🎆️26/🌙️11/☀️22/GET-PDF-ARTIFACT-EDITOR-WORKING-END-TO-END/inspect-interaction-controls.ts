import { runSteps, session, unfoldActionsRail, verdicts } from "./journey-kit.ts";

/** 🖱️ Lists the accessible selection, granularity and collaboration controls of the PDF editor. */
await runSteps(["controls"], { controls: async browser => {
  const pane = await session(browser, "en-US", "interaction-controls");
  try {
    await unfoldActionsRail(pane.page);
    const controls = await pane.page.evaluate(() => [...document.querySelectorAll("button,select,[role=button],[role=radio],[role=option]")].map(element => ({
      id: element.id, text: element.textContent?.trim().slice(0, 80), name: element.getAttribute("aria-label"), title: element.getAttribute("title"), pressed: element.getAttribute("aria-pressed"),
    })).filter(control => /select|granular|hover|presence|collaborat/iu.test([control.id, control.text, control.name, control.title].join(" "))));
    verdicts.push({ step: "inspect interaction controls", pass: controls.length > 0, evidence: { controls } });
  } finally { await pane.context.close(); }
} });

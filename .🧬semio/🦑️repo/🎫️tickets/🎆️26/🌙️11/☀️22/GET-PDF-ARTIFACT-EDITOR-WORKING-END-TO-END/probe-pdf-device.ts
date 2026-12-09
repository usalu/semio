import { runSteps, session, verdicts } from "./journey-kit.ts";

await runSteps(["command"], {
  command: async browser => {
    const pane = await session(browser, "de-DE", "device-probe");
    const controls = () => pane.page.evaluate(() => ({
      viewport: { width: innerWidth, height: innerHeight, touches: navigator.maxTouchPoints },
      controls: [...document.querySelectorAll("button,[role=tab],[data-active-tab-id]")].map(element => ({
        id: element.id, label: element.getAttribute("aria-label") ?? element.textContent?.trim().slice(0, 40),
        active: element.getAttribute("data-active-tab-id"), pressed: element.getAttribute("aria-pressed"),
        selected: element.getAttribute("aria-selected"),
        visible: element.getBoundingClientRect().width > 0,
      })).filter(row => row.visible && (row.label || row.id)).slice(0, 80),
    }));
    try {
      const before = await controls();
      const toggle = pane.page.locator('[id="ui.mobilePanel.toggle"][aria-pressed="false"]');
      const command = pane.page.locator('[id="framework.category.command"][aria-pressed="false"]');
      const target = await toggle.isVisible() ? toggle : command.locator("svg").first();
      const events: string[][] = [];
      await pane.page.exposeFunction("recordPdfDeviceEvent", (...row: string[]) => { if (events.length < 24) events.push(row); });
      await pane.page.evaluate(() => {
        const record = (window as unknown as { recordPdfDeviceEvent: (...row: string[]) => void }).recordPdfDeviceEvent;
        for (const type of ["pointerdown", "pointerup", "pointercancel", "click"]) {
          document.addEventListener(type, event => {
            const element = event.target as Element;
            record(type, element.tagName, element.closest("[id]")?.id ?? "", element.closest("[data-slot]")?.getAttribute("data-slot") ?? "");
          }, true);
        }
      });
      const tapped = await target.tap({ timeout: 5000 }).then(() => "ok", String);
      await pane.page.waitForTimeout(500);
      const afterToggle = await controls();
      const [chooser, pressed] = await Promise.all([
        pane.page.waitForEvent("filechooser", { timeout: 5000 }).catch(() => undefined),
        pane.press("openArtifactFile"),
      ]);
      verdicts.push({ step: "device command probe", pass: Boolean(chooser), evidence: { tapped, pressed, events, before, afterToggle, afterCommand: await controls() } });
    } finally { await pane.context.close(); }
  },
});

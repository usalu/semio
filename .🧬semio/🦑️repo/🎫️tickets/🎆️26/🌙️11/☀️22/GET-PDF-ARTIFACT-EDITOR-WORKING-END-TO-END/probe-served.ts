/** 👀️ Opens the served PDF editor once and prints what it shows and every console fault. */
import { runSteps, session } from "./journey-kit.ts";

await runSteps(["served"], {
  served: async browser => {
    const pane = await session(browser, "en-US", "served");
    await pane.page.waitForTimeout(5000);
    const canvases = await pane.page.locator(".semio-canvas-2d-host canvas").evaluateAll(nodes => nodes.map(node => ({ width: node.clientWidth, height: node.clientHeight })));
    console.log("canvases", JSON.stringify(canvases));
    console.log("faults", JSON.stringify(pane.faults));
    await pane.shot("served");
    await pane.close();
  },
});

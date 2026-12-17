import { chromium } from "playwright";

const browser = await chromium.launch();
try {
  for (const address of process.argv.slice(2)) {
    const page = await browser.newPage();
    await page.goto(address, { waitUntil: "domcontentloaded", timeout: 120000 });
    await page.getByText(/^Nodes\s*\[12\]/i).first().waitFor({ timeout: 90000 }).catch(() => undefined);
    await page.waitForTimeout(5000);
    const data = await page.evaluate(() => {
      const debugNode = element => {
        const key = Object.keys(element).find(key => key.startsWith("__reactFiber$"));
        return key ? element[key] : undefined;
      };
      const roots = [...document.querySelectorAll("[data-ui-surface-shell]")].map(element => {
        let fiber = debugNode(element);
        while (fiber && !fiber.memoizedProps?.record) fiber = fiber.return;
        const props = fiber?.memoizedProps;
        const records = props?.context?.store?.getState().nodes;
        return {
          key: element.getAttribute("data-ui-node-key"),
          role: element.getAttribute("aria-label"),
          tags: [...element.children].map(node => node.tagName),
          progress: [...element.querySelectorAll("progress")].map(node => [node.value, node.max]),
          docBytes: props?.record?.component?.doc?.bytes.length,
          carriers: props?.record?.children?.map(id => {
            const node = records?.get(id);
            return { key: node?.key, children: node?.children?.map(subId => records?.get(subId)?.key) };
          }),
        };
      });
      return { title: document.title, canvases: document.querySelectorAll("canvas").length, roots, flags: [...document.querySelectorAll("[data-window-content-layout]")].map(element => [element.getAttribute("data-window-content-layout"), element.getAttribute("data-ui-node-key")]) };
    });
    console.log(JSON.stringify({ address, ...data }));
    await page.close();
  }
} finally {
  await browser.close();
}

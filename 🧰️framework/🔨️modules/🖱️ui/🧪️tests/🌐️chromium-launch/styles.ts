import type { Page } from "playwright";

/** 🎨 Compile the classes rendered by a browser fixture until layout stops introducing new ones. */
export async function observeFixtureStyles(page: Page, theme: { build(tokens: string[]): string }) {
  const style = await page.addStyleTag({ content: " " });
  const tokens = new Set<string>();
  const settle = async () => {
    for (let pass = 0; pass < 6; pass++) {
      const prior = tokens.size;
      for (const token of await page.evaluate(() => Array.from(document.querySelectorAll("[class]")).flatMap(el => Array.from(el.classList)))) tokens.add(token);
      if (prior === tokens.size && pass > 0) return;
      if (prior !== tokens.size) await style.evaluate((node, css) => { node.textContent = css; }, theme.build([...tokens]));
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    }
    throw new Error("Unstable fixture classes");
  };
  return settle;
}

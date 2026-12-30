import { chromium } from "playwright";
const browser = await chromium.launch({ channel: "chrome" });
for (const width of [1024, 1280]) for (const route of ["block2d", "block3d", "block5d"]) {
  const page = await browser.newPage({ viewport: { width, height: 768 }, locale: process.argv[2] ?? "en-US" });
  await page.goto(`http://localhost:6310/${route}/`);
  await page.waitForSelector("[data-semio-os-ready]", { state: "attached" });
  await page.waitForTimeout(1500);
  if (process.argv[3] === "fixed") {
    await page.addStyleTag({ content: '@media (max-width:1279px){[data-slot="navbar-centered"] [data-slot="control-hotkey"]{display:none}} [data-slot="navbar-centered"], [data-slot="navbar-centered"]>*, [data-slot="navbar-centered"] [data-slot="select-trigger"]{min-width:0} div:has(>[data-slot="navbar-centered"]){max-width:100%}' });
    await page.waitForTimeout(500);
    await page.screenshot({ path: `${import.meta.dirname}/🗑️generated/renderer-opening/navbar-${route}-${width}-${process.argv[2]}.png`, clip: { x: 0, y: 0, width, height: 40 } });
  }
  console.log(width, route, JSON.stringify(await page.evaluate(() => {
    const centered = document.querySelector('[data-slot="navbar-centered"]')!;
    const scroller = centered.parentElement!.parentElement!;
    return { band: [Math.round(scroller.getBoundingClientRect().width), scroller.scrollWidth], cells: Array.from(centered.firstElementChild!.children).map(cell => [cell.tagName, cell.getAttribute("data-slot") ?? cell.firstElementChild?.getAttribute("data-slot"), Math.round(cell.getBoundingClientRect().width), Array.from(cell.querySelectorAll("[data-slot]")).map(node => node.getAttribute("data-slot")).filter((value, index, all) => all.indexOf(value) === index).join(",")]) };
  })));
  await page.close();
}
await browser.close();

import { close, session } from "./checks-lib.mjs";
import { clickShapeViewport } from "./drawn-points.mjs";

const url = process.argv[2];
const browser = await session(url);
const {page} = browser;
const scene = '#cad-play-shape [data-instances-json]';
const action = name => page.locator(`[data-semio-browser-document-action="${name}"]:visible`).first();
const state = () => page.evaluate(selector => {
  const visible = node => node.getClientRects().length > 0;
  const summarize = node => ({text: node.textContent?.trim().slice(0,200), values: Object.fromEntries([...node.attributes].filter(attribute => attribute.name.startsWith("data-") || ["role","aria-label","aria-expanded","aria-selected","id"].includes(attribute.name)).map(attribute => [attribute.name,attribute.value.slice(0,160)]))});
  return {
    url: location.href,
    scene: [...document.querySelectorAll(selector)].filter(visible).map(node => ({count: JSON.parse(node.getAttribute("data-instances-json") ?? "[]").length, parents: [node.parentElement,node.parentElement?.parentElement,node.closest("[data-program-instance-id]")].filter(Boolean).map(summarize)})),
    document: [...document.querySelectorAll("[data-semio-browser-documents], [data-semio-browser-document], [role=dialog], [data-slot*=document], [data-semio-browser-document-state]")].filter(visible).slice(0,18).map(summarize),
  };
}, scene);

try {
  await page.goto(url, {waitUntil:"domcontentloaded",timeout:120000});
  await page.waitForFunction(selector => JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]").length > 0, scene);
  const initial = await page.locator(scene).evaluate(node => JSON.parse(node.getAttribute("data-instances-json")).length);
  await browser.interaction("Line");
  await clickShapeViewport(page, [360, 287], [[0.52,0.65]]);
  await page.waitForFunction(() => document.querySelector('#cad-play-shape [data-slot="window-tool-step-text"]')?.textContent?.includes("end point"));
  await clickShapeViewport(page, [497, 283], [[0.71,0.64]]);
  await page.waitForFunction(({selector,count}) => JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]").length === count, {selector:scene,count:initial+1});
  await page.waitForSelector("[data-semio-browser-documents]:visible");
  console.log("before", JSON.stringify(await state()));
  await action("new").click();
  for (const delay of [100, 750, 2500, 4000]) {
    await page.waitForTimeout(delay);
    console.log("after", JSON.stringify(await state()));
  }
  if (await action("list").isVisible()) {
    await action("list").click();
    console.log("catalog", JSON.stringify(await state()));
  }
} finally {
  await close();
}

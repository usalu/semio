import {example, panel, type Context, type Scenario} from "../lib.ts";
import {annual, fresh, results, section, setting} from "../files.ts";

const DESKTOP = {width: 1600, height: 1000};
const SIZES: [string, {width: number; height: number}][] = [["desktop", DESKTOP], ["small", {width: 1280, height: 720}], ["phone", {width: 390, height: 844}]];

/** 📐️ Controls outside the window or covered by another control, and horizontal page overflow. */
const layout = (context: Context): Promise<{off: string[]; covered: string[]; overflow: number; controls: number}> => context.page.evaluate(() => {
  const name = (element: Element) => (element.id || element.getAttribute("aria-label") || element.textContent || element.tagName).trim().slice(0, 70);
  const scrolls = (element: Element) => {
    for (let parent = element.parentElement; parent && parent !== document.body; parent = parent.parentElement) {
      const style = getComputedStyle(parent);
      if (/(auto|scroll)/u.test(style.overflowX + style.overflowY) && (parent.scrollWidth > parent.clientWidth || parent.scrollHeight > parent.clientHeight)) return true;
    }
    return false;
  };
  const off: string[] = [], covered: string[] = [];
  let controls = 0;
  for (const element of document.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], [role="tab"], [role="combobox"], [role="slider"], [role="menuitem"]')) {
    const box = element.getBoundingClientRect(), style = getComputedStyle(element);
    if (box.width < 2 || box.height < 2 || style.visibility !== "visible" || style.opacity === "0" || element.closest('[inert], [aria-hidden="true"], .sr-only')) continue;
    controls++;
    if (scrolls(element)) continue;
    if (box.left < -1 || box.top < -1 || box.right > innerWidth + 1 || box.bottom > innerHeight + 1) {off.push(name(element)); continue;}
    const top = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    if (top && !element.contains(top) && !top.contains(element)) covered.push(`${name(element)} under ${name(top)}`);
  }
  return {off, covered, overflow: document.documentElement.scrollWidth - innerWidth, controls};
});

/** 🌗️ Visible texts whose contrast with their background is below WCAG AA. */
const contrast = (context: Context): Promise<{low: string[]; texts: number}> => context.page.evaluate(() => {
  const paint = document.createElement("canvas").getContext("2d", {willReadFrequently: true})!;
  const rgba = (color: string) => {
    paint.clearRect(0, 0, 1, 1);
    paint.fillStyle = color;
    paint.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = paint.getImageData(0, 0, 1, 1).data;
    return [r!, g!, b!, a! / 255];
  };
  const over = (top: number[], under: number[]) => [0, 1, 2].map(channel => top[channel]! * top[3]! + under[channel]! * (1 - top[3]!)).concat(1);
  const luminance = (color: number[]) => [0.2126, 0.7152, 0.0722].reduce((sum, weight, channel) => {
    const value = color[channel]! / 255;
    return sum + weight * (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  }, 0);
  const background = (element: Element) => {
    const layers: number[][] = [];
    for (let at: Element | null = element; at; at = at.parentElement) {
      const color = rgba(getComputedStyle(at).backgroundColor);
      if (color[3]) layers.unshift(color);
      if (color[3] === 1) break;
    }
    return layers.reduce((under, layer) => over(layer, under), document.documentElement.classList.contains("dark") ? [0, 0, 0, 1] : [255, 255, 255, 1]);
  };
  const low: string[] = [];
  let texts = 0;
  for (const element of document.querySelectorAll<HTMLElement>("body *")) {
    const own = [...element.childNodes].filter(child => child.nodeType === 3).map(child => child.textContent ?? "").join("").trim();
    if (!own || !element.getClientRects().length || element.closest('canvas, .sr-only, [disabled], [aria-disabled="true"], [aria-hidden="true"]')) continue;
    const style = getComputedStyle(element);
    if (style.visibility !== "visible") continue;
    texts++;
    const under = background(element), a = luminance(over(rgba(style.color), under)), b = luminance(under);
    const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05), size = parseFloat(style.fontSize);
    if (ratio < (size >= 24 || size >= 18.66 && Number(style.fontWeight) >= 700 ? 3 : 4.5)) low.push(`${own.slice(0, 40)} ${ratio.toFixed(2)}`);
  }
  return {low: [...new Set(low)], texts};
});

export const scenario: Scenario = {id: "appearance", title: "Dark and light, desktop, small and phone windows", async run(context) {
  await context.page.setViewportSize(DESKTOP);
  await fresh(context);
  await example(context, /bestest[ -]?600\b/iu);
  context.check("annual run", await annual(context));
  try {
    for (const appearance of ["light", "dark"] as const) {
      await context.page.setViewportSize(DESKTOP);
      if (!context.check(`${appearance} chosen`, await setting(context, "framework.settings.appearance", appearance === "dark" ? /^(dark|dunkel)$/iu : /^(light|hell)$/iu))) continue;
      await context.page.keyboard.press("Escape");
      await context.page.waitForTimeout(500);
      context.check(`${appearance} applied`, await context.page.evaluate(() => document.documentElement.classList.contains("dark")) === (appearance === "dark"));
      for (const [size, viewport] of SIZES) {
        await context.page.setViewportSize(viewport);
        await context.page.waitForTimeout(1500);
        const views: [string, () => Promise<unknown>][] = [
          ["model", async () => {}],
          ["tree", () => panel(context, "artifact")],
          ["results", async () => await results(context) && await section(context, /^Annual summary$/u)],
          ["chart", async () => await results(context) && await section(context, /^Monthly end use$/u)],
        ];
        for (const [view, open] of views) {
          const id = `${appearance} ${size} ${view}`;
          await open();
          await context.page.waitForTimeout(800);
          const found = await layout(context);
          context.check(`${id} controls on screen`, found.controls > 0 && !found.off.length && found.overflow <= 1, `${found.off.length} off screen, page overflow ${found.overflow} px: ${found.off.slice(0, 6).join(" ; ")}`);
          context.check(`${id} controls not covered`, !found.covered.length, `${found.covered.length}: ${found.covered.slice(0, 5).join(" ; ")}`);
          const read = await contrast(context);
          context.check(`${id} contrast`, read.texts > 0 && !read.low.length, `${read.low.length} of ${read.texts}: ${read.low.slice(0, 6).join(" ; ")}`);
          await context.shot(id.replaceAll(" ", "-"));
        }
        context.check(`${appearance} ${size} 3d window has an extent`, size === "phone" || (await context.page.locator('[data-surface-id*="energy.model.3d"]').first().boundingBox().catch(() => null))?.width > 200);
      }
    }
  } finally {
    await context.page.setViewportSize(DESKTOP);
    await setting(context, "framework.settings.appearance", /^(system)$/iu);
    await context.page.keyboard.press("Escape");
  }
}};

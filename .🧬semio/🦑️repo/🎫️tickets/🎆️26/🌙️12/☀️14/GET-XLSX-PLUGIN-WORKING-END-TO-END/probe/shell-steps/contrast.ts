/** 🌗️ Contrast of every shown text against what lies behind it, in light and dark (WCAG 2.2: 4.5, large text 3), and every text cut off by its box. */
export default async (j: any) => {
  const parts: string[] = [];
  const measure = () => j.page.evaluate(() => {
    const canvas = document.createElement("canvas"); canvas.width = canvas.height = 1;
    const pen = canvas.getContext("2d", { willReadFrequently: true })!;
    const rgba = (color: string): [number, number, number, number] => { pen.clearRect(0, 0, 1, 1); pen.fillStyle = color; pen.fillRect(0, 0, 1, 1); const [r, g, b, a] = pen.getImageData(0, 0, 1, 1).data; return [r!, g!, b!, a! / 255]; };
    const over = (top: number[], under: number[]) => [0, 1, 2].map((i) => top[i]! * top[3]! + under[i]! * (1 - top[3]!));
    const light = (c: number[]) => { const [r, g, b] = c.map((v) => { const s = v / 255; return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!; };
    const found = new Map<string, string>(), cut = new Map<string, string>();
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const text = node.textContent!.trim(), e = node.parentElement!;
      if (!text || e.closest(".sr-only, [aria-hidden=true], script, style")) continue;
      const box = e.getBoundingClientRect(), s = getComputedStyle(e);
      if (!box.width || !box.height || s.visibility === "hidden") continue;
      const [x, y] = [box.x + Math.min(box.width / 2, 20), box.y + box.height / 2];
      const stack = document.elementsFromPoint(x, y); if (!stack.length) continue;
      if (stack[0] !== e && !e.contains(stack[0]!) && !stack[0]!.contains(e)) continue;
      let opacity = 1; for (let p: Element | null = e; p; p = p.parentElement) opacity *= Number(getComputedStyle(p).opacity);
      let back = rgba(getComputedStyle(document.documentElement).backgroundColor); if (back[3] < 1) back = rgba(getComputedStyle(document.body).backgroundColor);
      let under: number[] = back[3] < 1 ? [255, 255, 255] : back.slice(0, 3);
      for (const layer of stack.slice(Math.max(0, stack.indexOf(e))).reverse()) under = over(rgba(getComputedStyle(layer).backgroundColor), under);
      const ink = rgba(s.color), shown = over([...ink.slice(0, 3), ink[3] * opacity], under);
      const [a, b] = [light(shown), light(under)], ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      const size = parseFloat(s.fontSize), large = size >= 24 || (size >= 18.66 && Number(s.fontWeight) >= 700);
      const off = !!e.closest(":disabled, [aria-disabled=true]");
      const key = `${s.color}|${under.map(Math.round)}|${opacity}`;
      if (ratio < (large ? 3 : 4.5) && !off && !found.has(key)) found.set(key, `${ratio.toFixed(2)} "${text.slice(0, 26)}" ${size}px ${e.closest("[data-slot]")?.getAttribute("data-slot")} ink ${shown.map(Math.round)} on ${under.map(Math.round)} opacity ${opacity.toFixed(2)}`);
      if (/(hidden|clip)/u.test(s.overflowX) && e.scrollWidth > e.clientWidth + 1 && !e.closest("[role=gridcell]")) cut.set(text, `"${text.slice(0, 40)}" ${e.clientWidth}/${e.scrollWidth} title ${!!(e.closest("[title]"))}`);
    }
    return `low contrast ${found.size}\n  ${[...found.values()].join("\n  ")}\ncut text ${cut.size}: ${[...cut.values()].join("; ")}`;
  });
  for (const scheme of ["light", "dark"] as const) {
    await j.page.emulateMedia({ colorScheme: scheme }); await j.page.waitForTimeout(1_200);
    parts.push(`== ${scheme}\n${await measure()}`); await j.shot(`scheme-${scheme}`);
  }
  await j.page.emulateMedia({ colorScheme: "light" });
  return parts.join("\n");
};

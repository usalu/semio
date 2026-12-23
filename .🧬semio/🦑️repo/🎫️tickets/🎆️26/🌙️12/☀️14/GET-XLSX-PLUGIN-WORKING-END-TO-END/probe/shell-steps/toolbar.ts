/** 🧰️ The format buttons of the front window: the row, its scroller, and each button with the room its label needs. */
export default async (j: any, { centre, touch, width }: any) => {
  const [x, y] = await centre("B2");
  if (width < 1000) { await touch("touchStart", x, y); await touch("touchEnd"); } else await j.page.mouse.click(x, y);
  await j.page.waitForTimeout(1200);
  await j.shot("toolbar");
  return j.page.evaluate(() => {
    const first = [...document.querySelectorAll("button, [role=button]")].find((e) => /^(Bold|Fett)/u.test(e.getAttribute("aria-label") ?? e.textContent ?? ""));
    if (!first) return "no Bold button";
    const lines: string[] = [];
    for (let e: Element | null = first, depth = 0; e && depth < 9; e = e.parentElement, depth += 1) { const b = e.getBoundingClientRect(), s = getComputedStyle(e); lines.push(`${"^".repeat(depth)}${e.tagName.toLowerCase()}[${e.getAttribute("data-slot") ?? ""}] ${Math.round(b.width)}x${Math.round(b.height)}@${Math.round(b.x)},${Math.round(b.y)} scroll ${e.scrollWidth}/${e.clientWidth} overflow ${s.overflowX} display ${s.display} flex ${s.flex} minW ${s.minWidth} class ${(e.className?.toString() ?? "").slice(0, 150)}`); }
    const row = first.parentElement!.children.length > 2 ? first.parentElement! : first.parentElement!.parentElement!;
    return `${lines.join("\n")}\nrow of ${row.children.length}: ${[...row.querySelectorAll("button, select, input")].map((e) => { const b = e.getBoundingClientRect(); return `${(e.getAttribute("aria-label") ?? e.textContent ?? "").trim().slice(0, 16)} ${Math.round(b.width)}x${Math.round(b.height)}@${Math.round(b.x)} needs ${e.scrollWidth}`; }).join("; ")}\n${first.outerHTML.slice(0, 900)}`;
  });
};
